//! Chapter summaries and the older-chapter queue.

use super::*;

impl FolioApp {
    /// The author pressed Summarize. Every older chapter that would reach the AI
    /// without a usable summary is written first, so the story-so-far block is
    /// complete before the open chapter itself is refreshed.
    pub(crate) fn summarize_chapter(&mut self, story_index: usize, chapter_index: usize) {
        if self.job.is_some() {
            self.notify("Wait for the current reply to finish first.", false);
            return;
        }
        // A manual summarize is never the run that starts a chapter afterwards.
        self.generate_after_summaries = false;
        let window = self.library.settings.recent_window();
        let Some(story) = self.library.stories.get(story_index) else {
            return;
        };
        let Some(chapter) = story.chapters.get(chapter_index) else {
            return;
        };
        if chapter.words() == 0 {
            self.notify(
                "Write a little first — there is nothing to summarize yet.",
                false,
            );
            return;
        }
        let story_id = story.key.clone();
        let asked_title = chapter.title.clone();
        let ids = summary_queue(story, chapter_index, window);
        let total = ids.len();
        self.summary_queue = ids.into_iter().map(|id| (story_id.clone(), id)).collect();
        self.summary_batch = Some(SummaryBatch { total, asked_title });
        if total > 1 {
            self.notify(
                format!(
                    "Summarizing {} — the story so far is rebuilt from them.",
                    plural(total, "chapter", "chapters")
                ),
                false,
            );
        }
        self.start_next_summary();
    }

    /// Summarize a chapter picked by its ids, from the chapter menu or the
    /// edit dialog. A saved summary is only replaced after the author confirms.
    pub(crate) fn ask_summarize_chapter(&mut self, story_id: String, chapter_id: String) {
        if self.job.is_some() {
            self.notify("Wait for the current reply to finish first.", false);
            return;
        }
        let Some((summarized, title)) = self
            .library
            .story(&story_id)
            .and_then(|story| story.chapter(&chapter_id))
            .map(|chapter| (chapter.is_summarized(), chapter.title.clone()))
        else {
            return;
        };
        if summarized {
            self.confirm = Some(Confirm::Summarize {
                story_id,
                chapter_id,
                title,
            });
        } else {
            self.summarize_chapter_by_id(&story_id, &chapter_id);
        }
    }

    /// Start the summary run for a chapter chosen by id, and open the chapter
    /// dialog so the author can watch the summary being written.
    pub(crate) fn summarize_chapter_by_id(&mut self, story_id: &str, chapter_id: &str) {
        let Some(story_index) = self
            .library
            .stories
            .iter()
            .position(|story| story.key == story_id)
        else {
            return;
        };
        let Some(chapter_index) = self.library.stories[story_index]
            .chapters
            .iter()
            .position(|chapter| chapter.key == chapter_id)
        else {
            return;
        };
        if let Some(chapter) = self.library.stories[story_index]
            .chapters
            .get(chapter_index)
        {
            self.chapter_editor = Some(ChapterDraft {
                story_id: story_id.to_string(),
                chapter_id: chapter_id.to_string(),
                title: chapter.title.clone(),
                summary: chapter.summary.clone(),
            });
        }
        self.summarize_chapter(story_index, chapter_index);
    }

    /// The text to show in the chapter dialog while its summary is written:
    /// the blocks already done plus the block or merge in flight.
    pub(crate) fn summary_live_text(&self, story_id: &str, chapter_id: &str) -> Option<String> {
        let job = self.job.as_ref()?;
        if job.story_id != story_id || job.chapter_id != chapter_id {
            return None;
        }
        let JobKind::Summary { step } = &job.kind else {
            return None;
        };
        let run = self.summary_run.as_ref()?;
        if run.story_id != story_id || run.chapter_id != chapter_id {
            return None;
        }
        let mut text = String::new();
        if !matches!(step, SummaryStep::Merge) && !run.parts.is_empty() {
            text.push_str(&run.parts.join("\n\n"));
            text.push_str("\n\n");
        }
        text.push_str(&job.stream.text);
        Some(text)
    }

    /// Pull the next chapter off the queue and either summarize it locally or
    /// start a block-wise run. Ends the batch when the queue runs dry.
    pub(crate) fn start_next_summary(&mut self) {
        if self.job.is_some() {
            return;
        }
        let Some((story_id, chapter_id)) = self.summary_queue.pop_front() else {
            self.finish_summary_batch();
            return;
        };
        self.summary_run = None;
        if self.library.settings.is_demo() {
            self.write_local_summary(story_id, chapter_id);
            // Local summaries are instant, so the whole batch runs in one frame.
            self.start_next_summary();
            return;
        }
        let block_size = ai::summary_block_size(&self.library.settings);
        let Some((source, base_len, base_hash, blocks)) = self
            .library
            .story(&story_id)
            .and_then(|story| story.chapter(&chapter_id))
            .map(|chapter| {
                let source = chapter.body.clone();
                let blocks = ai::summary_blocks(&source, block_size);
                let base_len = source.chars().count();
                let base_hash = crate::model::content_hash(&source);
                (source, base_len, base_hash, blocks)
            })
        else {
            self.start_next_summary();
            return;
        };
        if blocks.is_empty() {
            self.start_next_summary();
            return;
        }
        self.summary_run = Some(SummaryRun {
            story_id,
            chapter_id,
            source,
            blocks,
            next: 0,
            parts: Vec::new(),
            base_len,
            base_hash,
            attempts: 0,
        });
        self.start_next_summary_step();
    }

    /// Start the next request of the current chapter: the next block, or the
    /// final pass that rewrites the block summaries as one text.
    pub(crate) fn start_next_summary_step(&mut self) {
        if self.job.is_some() {
            return;
        }
        let Some(run) = self.summary_run.as_ref() else {
            return;
        };
        let story_id = run.story_id.clone();
        let chapter_id = run.chapter_id.clone();
        let Some(story) = self.library.story(&story_id) else {
            self.abort_summary_run("The story is no longer here.");
            return;
        };
        let Some(chapter) = story.chapter(&chapter_id) else {
            self.abort_summary_run("The chapter is no longer here.");
            return;
        };
        let (step, prompt, words, temperature) = if run.next < run.blocks.len() {
            let range = run.blocks[run.next].clone();
            let passage = run.source.get(range).unwrap_or_default();
            // A one-block chapter is summarized against the whole-chapter range
            // right away; longer chapters keep the per-block target and get the
            // range in the merge pass.
            let single = (run.blocks.len() == 1).then(|| {
                ai::summary_range(
                    run.source.split_whitespace().count(),
                    &self.library.settings,
                )
            });
            let prompt = ai::summary_block_prompt(
                story,
                chapter,
                passage,
                run.next,
                run.blocks.len(),
                &self.library.settings,
                single,
                &run.parts,
            );
            let words = single
                .map(|(_, max)| max)
                .unwrap_or_else(|| ai::summary_block_words(&self.library.settings));
            (SummaryStep::Block(run.next), prompt, words, 0.3_f32)
        } else if run.blocks.len() > 1 {
            // Every block is done. Only now are the independent parts joined:
            // the merge prompt reads the whole combined text and rewrites it
            // inside the chapter's summary range.
            let combined = run.parts.join("\n\n");
            let (min, max) = ai::summary_range(
                run.source.split_whitespace().count(),
                &self.library.settings,
            );
            let prompt = ai::summary_merge_prompt(&combined, min, max);
            (SummaryStep::Merge, prompt, max, 0.2_f32)
        } else {
            // A one-block chapter is already one text; there is nothing to
            // merge. This is reached only by a retry after the block succeeded.
            let summary = run.parts.first().cloned().unwrap_or_default();
            let (base_len, base_hash) = (run.base_len, run.base_hash);
            self.summary_run = None;
            self.store_chapter_summary(story_id, chapter_id, summary, base_len, base_hash, "ai");
            self.start_next_summary();
            return;
        };
        let mut settings = self.library.settings.clone();
        // A summary is a record, not a scene: keep the model close to the facts
        // even when the author likes a lively prose temperature. The summary's
        // own ceiling also decides the reply tokens; the prose reply cap must
        // not silently cut a long chapter's memory short.
        settings.temperature = settings.temperature.min(temperature);
        settings.max_tokens = settings.max_tokens.max(ai::target_reply_tokens(words));
        let (rx, cancel) = start_stream(
            settings,
            prompt,
            Vec::new(),
            String::new(),
            Some(ai::SUMMARY_SYSTEM_PROMPT.to_string()),
            words,
            true,
        );
        self.job = Some(Job {
            kind: JobKind::Summary { step },
            story_id,
            chapter_id,
            stream: StreamFold::default(),
            rx,
            cancel,
            _started: Instant::now(),
        });
    }

    /// Fold one finished summary reply into the run. A block updates the
    /// running summary and starts the next step; the merge step stores the
    /// final text.
    pub(crate) fn apply_summary_reply(
        &mut self,
        step: SummaryStep,
        story_id: String,
        chapter_id: String,
        text: String,
    ) {
        let Some(run) = self.summary_run.as_ref() else {
            return;
        };
        if run.story_id != story_id || run.chapter_id != chapter_id {
            return;
        }
        if expected_summary_step(run) != step {
            return;
        }
        let (summary, _cut) = ai::complete_summary(&text);
        if summary.trim().is_empty() {
            self.summary_failed(step, "The summary reply had no text.".to_string());
            return;
        }
        // Do not cut the reply to the word target here: a cut always drops the
        // end of the passage, which is exactly the part a memory must keep.
        // The prompt asks for the length; the model may run a little over.
        let (next, total, base_len, base_hash) = {
            let run = self.summary_run.as_ref().expect("checked above");
            (run.next, run.blocks.len(), run.base_len, run.base_hash)
        };
        match step {
            SummaryStep::Block(index) if index == next => {
                let done = {
                    let run = self.summary_run.as_mut().expect("checked above");
                    // Blocks stay independent; the merge pass joins them later.
                    run.parts.push(summary);
                    run.next += 1;
                    run.attempts = 0;
                    run.next >= total
                };
                if done && total <= 1 {
                    let (summary, base_len, base_hash) = {
                        let run = self.summary_run.as_ref().expect("checked above");
                        (
                            run.parts.first().cloned().unwrap_or_default(),
                            run.base_len,
                            run.base_hash,
                        )
                    };
                    self.summary_run = None;
                    self.store_chapter_summary(
                        story_id, chapter_id, summary, base_len, base_hash, "ai",
                    );
                    self.start_next_summary();
                } else {
                    // The next step is the following block or, after the last
                    // block, the merge pass.
                    self.start_next_summary_step();
                }
            }
            SummaryStep::Merge => {
                self.summary_run = None;
                self.store_chapter_summary(
                    story_id, chapter_id, summary, base_len, base_hash, "ai",
                );
                self.start_next_summary();
            }
            _ => {}
        }
    }

    /// A block or merge request failed. Retry the same step once; if it fails
    /// again, keep the old summary. A failed merge after a successful block run
    /// saves the combined block summary rather than throwing the work away.
    pub(crate) fn summary_failed(&mut self, step: SummaryStep, error: String) {
        let Some(run) = self.summary_run.as_mut() else {
            return;
        };
        if expected_summary_step(run) != step {
            return;
        }
        if run.attempts == 0 {
            run.attempts = 1;
            self.start_next_summary_step();
            return;
        }
        let (story_id, chapter_id, combined, base_len, base_hash) = (
            run.story_id.clone(),
            run.chapter_id.clone(),
            run.parts.join("\n\n"),
            run.base_len,
            run.base_hash,
        );
        self.summary_run = None;
        if step == SummaryStep::Merge && !combined.trim().is_empty() {
            self.store_chapter_summary(story_id, chapter_id, combined, base_len, base_hash, "ai");
            self.notify(
                format!(
                    "The final merge failed, so the combined block summary was saved. ({error})"
                ),
                true,
            );
            self.start_next_summary();
            return;
        }
        self.summary_queue.clear();
        self.summary_batch = None;
        self.generate_after_summaries = false;
        self.notify(format!("AI request failed: {error}"), true);
    }

    fn abort_summary_run(&mut self, reason: &str) {
        self.summary_run = None;
        self.summary_queue.clear();
        self.summary_batch = None;
        self.generate_after_summaries = false;
        self.notify(reason, true);
    }

    fn store_chapter_summary(
        &mut self,
        story_id: String,
        chapter_id: String,
        text: String,
        base_len: usize,
        base_hash: u64,
        source: &str,
    ) {
        let (summary, cut) = ai::complete_summary(&text);
        if summary.trim().is_empty() {
            self.notify("The summary reply had no text.", true);
            return;
        }
        if let Some(chapter) = self
            .library
            .story_mut(&story_id)
            .and_then(|story| story.chapter_mut(&chapter_id))
        {
            chapter.summary = summary.clone();
            chapter.summary_source = source.to_string();
            chapter.summary_body_len = base_len;
            chapter.summary_body_hash = base_hash;
            self.mark_dirty();
        }
        // A chapter dialog may be open to watch the run; show the finished text.
        if let Some(draft) = self.chapter_editor.as_mut() {
            if draft.story_id == story_id && draft.chapter_id == chapter_id {
                draft.summary = summary;
            }
        }
        if cut {
            self.notify(
                "The summary came back cut off; it was trimmed to its last finished sentence.",
                false,
            );
        }
    }

    /// Write a summary without an endpoint: three picked sentences, free and
    /// instant.
    pub(crate) fn write_local_summary(&mut self, story_id: String, chapter_id: String) {
        let Some(chapter) = self
            .library
            .story(&story_id)
            .and_then(|s| s.chapter(&chapter_id))
        else {
            return;
        };
        let summary = ai::local_summary(chapter);
        let body_len = chapter.body.chars().count();
        let body_hash = crate::model::content_hash(&chapter.body);
        if let Some(story) = self.library.story_mut(&story_id) {
            if let Some(chapter) = story.chapter_mut(&chapter_id) {
                chapter.summary = summary.clone();
                chapter.summary_source = "local".to_string();
                chapter.summary_body_len = body_len;
                chapter.summary_body_hash = body_hash;
            }
        }
        if let Some(draft) = self.chapter_editor.as_mut() {
            if draft.story_id == story_id && draft.chapter_id == chapter_id {
                draft.summary = summary;
            }
        }
        self.mark_dirty();
    }

    /// Nothing left to summarize: say what happened and forget the batch.
    pub(crate) fn finish_summary_batch(&mut self) {
        let Some(batch) = self.summary_batch.take() else {
            return;
        };
        self.mark_dirty();
        let note = if batch.total == 1 {
            format!("Summary saved for “{}”.", batch.asked_title)
        } else {
            format!(
                "{} summarized — the story so far is up to date.",
                plural(batch.total, "chapter", "chapters")
            )
        };
        self.notify(note, false);
        if std::mem::take(&mut self.generate_after_summaries) {
            self.begin_chapter_generation();
        }
    }

    /// Progress for the summary card: how many chapters of the run are done.
    pub(crate) fn summary_progress(&self) -> Option<(usize, usize)> {
        let batch = self.summary_batch.as_ref()?;
        let running = usize::from(
            self.job
                .as_ref()
                .is_some_and(|job| matches!(job.kind, JobKind::Summary { .. })),
        );
        let left = self.summary_queue.len() + running;
        Some((batch.total.saturating_sub(left), batch.total))
    }

    /// Which block is being written, if the open chapter has more than one.
    /// The merge pass has no block number of its own; see `summary_merging`.
    pub(crate) fn summary_block_progress(&self) -> Option<(usize, usize)> {
        let run = self.summary_run.as_ref()?;
        if run.blocks.len() <= 1 {
            return None;
        }
        let current = match self.job.as_ref().map(|job| &job.kind) {
            Some(JobKind::Summary {
                step: SummaryStep::Block(index),
            }) => (*index + 1).min(run.blocks.len()),
            _ => run.next.min(run.blocks.len()),
        };
        Some((current, run.blocks.len()))
    }

    /// True while the final pass is reading the combined block summaries.
    pub(crate) fn summary_merging(&self) -> bool {
        self.summary_run
            .as_ref()
            .is_some_and(|run| run.blocks.len() > 1 && run.next >= run.blocks.len())
    }

    /// Stop the whole summary run now. Whatever blocks are already finished
    /// are paid for, so they are saved as one text with the honest source
    /// "partial" rather than thrown away. When no block finished, the old
    /// summary stays and the notice says so.
    pub(crate) fn stop_summary_batch(&mut self) {
        crate::crash::note("stop summary batch");
        self.summary_queue.clear();
        self.summary_batch = None;
        self.generate_after_summaries = false;
        let run = self.summary_run.take();
        if self
            .job
            .as_ref()
            .is_some_and(|job| matches!(job.kind, JobKind::Summary { .. }))
        {
            // Dropping the job sets the worker's cancel flag.
            self.job = None;
        }
        let mut saved = false;
        if let Some(run) = run {
            let combined = run.parts.join("\n\n");
            if !combined.trim().is_empty() {
                self.store_chapter_summary(
                    run.story_id,
                    run.chapter_id,
                    combined,
                    run.base_len,
                    run.base_hash,
                    "partial",
                );
                saved = true;
            }
        }
        self.notify(
            if saved {
                "Summarizing stopped — the finished blocks were saved as a partial summary."
            } else {
                "Summarizing stopped — no block was finished, so the old summary stays."
            },
            false,
        );
    }
}

/// The step the run is waiting for: the next block, or the merge pass once
/// every block is done.
fn expected_summary_step(run: &SummaryRun) -> SummaryStep {
    if run.next < run.blocks.len() {
        SummaryStep::Block(run.next)
    } else {
        SummaryStep::Merge
    }
}

/// The chapters one Summarize press writes, in order: every missing older
/// summary first, then the open chapter itself.
pub(crate) fn summary_queue(story: &Story, position: usize, window: usize) -> Vec<String> {
    let mut ids: Vec<String> = story
        .chapters_needing_summary(position, window)
        .into_iter()
        .map(|chapter| chapter.key.clone())
        .collect();
    if let Some(chapter) = story.chapters.get(position) {
        ids.push(chapter.key.clone());
    }
    ids
}
