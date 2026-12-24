//! Whole-chapter generation: the new chapter, its draft and the two-phase job.
//!
//! The prompts and the plan live in `crate::ai::generate`; this module only
//! drives the state: plan first, then one block per reply.

use super::*;

/// One AI job at a time: a running reply blocks a new chapter generation.
pub(super) fn generation_is_blocked(job: Option<&Job>) -> bool {
    job.is_some()
}

/// An author's title never changes. Otherwise the plan may propose one, and
/// without a proposal the chapter keeps its numbered title.
pub(super) fn resolve_generated_title(
    given: &str,
    plan_title: Option<&str>,
    fallback: &str,
) -> String {
    let given = given.trim();
    if !given.is_empty() {
        return given.to_string();
    }
    if let Some(title) = plan_title.map(str::trim).filter(|title| !title.is_empty()) {
        return title.to_string();
    }
    fallback.to_string()
}

/// An empty chapter at the end of the story, with the number in its title.
pub(super) fn new_generated_chapter(story: &Story, title: &str) -> Chapter {
    Chapter {
        key: crate::model::chapter_key(&story.key, story.next_chapter.max(1)),
        title: title.to_string(),
        body: String::new(),
        summary: String::new(),
        summary_source: String::new(),
        summary_body_len: 0,
        summary_body_hash: 0,
        chat: Vec::new(),
        chat_summary: String::new(),
        steering: String::new(),
        draft: None,
        formats: Vec::new(),
    }
}

/// Remove the empty chapter a generation created. A chapter with text in its
/// body is kept, so deleting a draft never destroys typed prose.
pub(super) fn remove_empty_generated_chapter(story: &mut Story, chapter_id: &str) -> bool {
    let Some(index) = story
        .chapters
        .iter()
        .position(|chapter| chapter.key == chapter_id)
    else {
        return false;
    };
    if !story.chapters[index].body.trim().is_empty() {
        return false;
    }
    story.chapters.remove(index);
    story.open_chapter = if story.chapters.is_empty() {
        0
    } else {
        story.open_chapter.min(story.chapters.len() - 1)
    };
    true
}

/// What follows a finished block: the next planned beat, another content block
/// because the chapter is still short, the short aftermath, or the end.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum NextBlock {
    Content(usize),
    Closing,
    Done,
}

pub(super) fn next_generation_step(
    closed: bool,
    next: usize,
    blocks: usize,
    target_words: u32,
    written_words: usize,
    planned_blocks: usize,
) -> NextBlock {
    if next < blocks {
        NextBlock::Content(next)
    } else if closed {
        NextBlock::Done
    } else if needs_another_block(target_words, written_words, blocks, planned_blocks) {
        NextBlock::Content(next)
    } else {
        NextBlock::Closing
    }
}

/// The last block is always a short aftermath, so the chapter lands instead of
/// stopping on the last action beat.
pub(super) fn add_closing_beat(beats: &mut Vec<String>) {
    let number = beats.len() + 1;
    beats.push(format!(
        "{number}. Aftermath: the consequence lands; nothing new begins."
    ));
}

/// Chapter ids in the recent window that would reach the AI without a summary.
pub(super) fn missing_recent_summaries(story: &Story, window: usize) -> Vec<String> {
    let end = story.chapters.len();
    let start = story.recent_start(end, window);
    story.chapters[start..end]
        .iter()
        .filter(|chapter| chapter.words() > 0 && !chapter.is_summarized())
        .map(|chapter| chapter.key.clone())
        .collect()
}

/// A block that came back short must not end the chapter. The target counts
/// as reached within 15%; after that a few extra blocks may follow the plan.
pub(super) fn needs_another_block(
    target_words: u32,
    written_words: usize,
    blocks_so_far: usize,
    planned_blocks: usize,
) -> bool {
    let short = (written_words as u64) * 100 < (target_words as u64) * 85;
    short && blocks_so_far < planned_blocks.saturating_add(6)
}

/// The draft is made against the empty body, so Accept appends the blocks.
pub(super) fn generated_draft(text: &str, stopped: bool) -> Draft {
    Draft {
        action: "generate".to_string(),
        text: text.to_string(),
        range: None,
        source: None,
        base_len: 0,
        base_hash: crate::model::content_hash(""),
        stopped,
    }
}

/// Finished blocks are joined with a blank line, never shortened to a target.
pub(super) fn append_generated_block(text: &str, block: &str) -> String {
    ai::assemble(&[text.to_string(), block.to_string()])
}

/// What the draft block shows while the next block streams: the finished
/// prefix plus the growing reply, which must not be trimmed mid-token.
pub(super) fn draft_text_while_writing(finished: &str, stream: &str) -> String {
    if finished.trim().is_empty() {
        stream.to_string()
    } else {
        format!("{}\n\n{}", finished.trim_end(), stream)
    }
}

/// Forget a run when its chapter (or, with an empty chapter id, its story) goes.
pub(super) fn clear_generation_for(
    run: &mut Option<GenChapterRun>,
    story_id: &str,
    chapter_id: &str,
) -> bool {
    let belongs = run.as_ref().is_some_and(|run| {
        run.story_id == story_id && (chapter_id.is_empty() || run.chapter_id == chapter_id)
    });
    if belongs {
        *run = None;
    }
    belongs
}

impl FolioApp {
    /// Chapter ids in the recent window that would reach the AI without a
    /// summary. Empty when the context is complete.
    pub(crate) fn missing_summaries(&self) -> Vec<String> {
        let Some(story) = self.library.stories.get(self.active_story) else {
            return Vec::new();
        };
        missing_recent_summaries(story, self.library.settings.recent_window())
    }

    /// Create the chapter, its empty draft and the first (planning) job.
    pub(crate) fn start_chapter_generation(&mut self) {
        if generation_is_blocked(self.job.as_ref()) {
            self.notify("Wait for the current reply to finish first.", false);
            return;
        }
        let missing = self.missing_summaries();
        if !missing.is_empty() {
            // Ask first: the new chapter would otherwise see less of the story
            // than the author expects.
            self.generate_missing = missing;
            self.generate_open = false;
            return;
        }
        self.generate_missing.clear();
        self.begin_chapter_generation();
    }

    /// Write the missing summaries, then start the generation on its own.
    pub(crate) fn summarize_before_generation(&mut self) {
        if self.job.is_some() {
            // Keep the missing list: the window can ask again once the reply is done.
            self.notify("Wait for the current reply to finish first.", false);
            return;
        }
        let ids = std::mem::take(&mut self.generate_missing);
        let Some(story) = self.library.stories.get(self.active_story) else {
            return;
        };
        if ids.is_empty() {
            return;
        }
        let asked_title = if ids.len() == 1 {
            story
                .chapters
                .iter()
                .find(|chapter| chapter.key == ids[0])
                .map(|chapter| chapter.title.clone())
                .unwrap_or_default()
        } else {
            String::new()
        };
        self.summary_queue = ids
            .iter()
            .map(|id| (story.key.clone(), id.clone()))
            .collect();
        self.summary_batch = Some(SummaryBatch {
            total: ids.len(),
            asked_title,
        });
        self.generate_after_summaries = true;
        self.start_next_summary();
    }

    /// The actual start, once the context is complete or the author agrees.
    pub(crate) fn begin_chapter_generation(&mut self) {
        if generation_is_blocked(self.job.as_ref()) {
            self.notify("Wait for the current reply to finish first.", false);
            return;
        }
        let words = self.generate_words.clamp(2000, 12000);
        let planned_blocks = ai::block_count(words, &self.library.settings);
        let (story_id, chapter, title, title_given, steering) = {
            let Some(story) = self.library.stories.get(self.active_story) else {
                return;
            };
            let given = self.generate_title.trim();
            let title_given = !given.is_empty();
            let title = resolve_generated_title(
                given,
                None,
                &format!("Chapter {}", story.chapters.len() + 1),
            );
            let chapter = new_generated_chapter(story, &title);
            (
                story.key.clone(),
                chapter,
                title,
                title_given,
                self.generate_steering.trim().to_string(),
            )
        };
        let chapter_id = chapter.key.clone();
        if let Some(story) = self.library.stories.get_mut(self.active_story) {
            story.chapters.push(chapter);
            story.next_chapter = story.next_chapter.max(1).saturating_add(1);
            story.open_chapter = story.chapters.len() - 1;
            self.active_chapter = story.open_chapter;
        }
        if let Some(chapter) = self
            .library
            .story_mut(&story_id)
            .and_then(|story| story.chapter_mut(&chapter_id))
        {
            chapter.draft = Some(generated_draft("", false));
        }
        self.editor_selection = None;
        self.mark_dirty();
        self.gen_run = Some(GenChapterRun {
            story_id,
            chapter_id,
            title,
            title_given,
            ending: String::new(),
            words,
            steering,
            blocks: Vec::new(),
            next: 0,
            text: String::new(),
            planned_blocks,
            closed: false,
        });
        self.generate_open = false;
        self.start_plan();
    }

    /// Ask for the outline. Its text never reaches the chapter draft.
    fn start_plan(&mut self) {
        let (settings, prompt, demo_plan, story_id, chapter_id) = {
            let Some(run) = self.gen_run.as_ref() else {
                return;
            };
            let Some(story) = self.library.story(&run.story_id) else {
                return;
            };
            let settings = self.library.settings.clone();
            let title_hint = run.title_given.then_some(run.title.as_str());
            let prompt = ai::plan_prompt(
                story,
                &settings,
                title_hint,
                run.words,
                run.planned_blocks,
                &run.steering,
            );
            let demo_plan = settings
                .is_demo()
                .then(|| ai::demo_plan(title_hint, run.planned_blocks));
            (
                settings,
                prompt,
                demo_plan,
                run.story_id.clone(),
                run.chapter_id.clone(),
            )
        };
        self.draft_live = None;
        self.draft_error = None;
        if let Some(text) = demo_plan {
            self.apply_plan_text(&text);
            return;
        }
        let (rx, cancel) =
            start_stream(settings, prompt, Vec::new(), String::new(), None, 0, false);
        self.job = Some(Job {
            kind: JobKind::GenerateChapter {
                step: GenerateStep::Plan,
            },
            story_id,
            chapter_id,
            stream: StreamFold::default(),
            rx,
            cancel,
            _started: Instant::now(),
        });
    }

    /// Write one block from the plan, showing its stream under the chapter.
    fn start_block(&mut self, block: usize) {
        let (settings, prompt, words, demo_text, story_id, chapter_id, draft) = {
            let Some(run) = self.gen_run.as_ref() else {
                return;
            };
            let Some(story) = self.library.story(&run.story_id) else {
                return;
            };
            let mut settings = self.library.settings.clone();
            let words = ai::block_target(&settings, run.words, &run.text);
            ai::reserve_chapter_reply(&mut settings, words);
            let prompt = ai::block_prompt(
                story,
                &settings,
                &run.blocks,
                block,
                &run.text,
                &run.title,
                &run.ending,
                run.words,
                &run.steering,
            );
            let demo_text = settings
                .is_demo()
                .then(|| ai::demo_chapter_block(story, &run.blocks, block, words));
            let mut draft = self
                .library
                .story(&run.story_id)
                .and_then(|story| story.chapter(&run.chapter_id))
                .and_then(|chapter| chapter.draft.clone())
                .unwrap_or_else(|| generated_draft("", false));
            draft.text.clone_from(&run.text);
            draft.stopped = false;
            (
                settings,
                prompt,
                words,
                demo_text,
                run.story_id.clone(),
                run.chapter_id.clone(),
                draft,
            )
        };
        if let Some(text) = demo_text {
            self.apply_block_text(&text);
            return;
        }
        let (rx, cancel) = start_stream(
            settings,
            prompt,
            Vec::new(),
            String::new(),
            None,
            words,
            false,
        );
        self.draft_live = Some(LiveDraft {
            story_id: story_id.clone(),
            chapter_id: chapter_id.clone(),
            draft,
            guard_attempt: 0,
        });
        self.draft_error = None;
        self.draft_follow = true;
        self.draft_reveal = true;
        self.job = Some(Job {
            kind: JobKind::GenerateChapter {
                step: GenerateStep::Block(block),
            },
            story_id,
            chapter_id,
            stream: StreamFold::default(),
            rx,
            cancel,
            _started: Instant::now(),
        });
    }

    /// Read the outline: take its title only when the author left the field
    /// empty, keep its beats and ask for the first block.
    pub(crate) fn apply_plan_text(&mut self, text: &str) {
        let Some(run) = self.gen_run.as_ref() else {
            return;
        };
        let plan = ai::parse_plan(text, run.planned_blocks);
        let title = if run.title_given {
            None
        } else {
            Some(resolve_generated_title(
                "",
                plan.title.as_deref(),
                &run.title,
            ))
        };
        let beats = plan.beats;
        let (story_id, chapter_id) = (run.story_id.clone(), run.chapter_id.clone());
        if let Some(run) = self.gen_run.as_mut() {
            if let Some(title) = title.as_ref() {
                run.title = title.clone();
            }
            run.ending = plan.ending.unwrap_or_default();
            run.blocks = beats;
            run.next = 0;
            run.closed = false;
        }
        if let Some(title) = title {
            if let Some(chapter) = self
                .library
                .story_mut(&story_id)
                .and_then(|story| story.chapter_mut(&chapter_id))
            {
                chapter.title = title;
                self.mark_dirty();
            }
        }
        self.start_block(0);
    }

    /// Store a finished block in the draft, then write the next one or finish.
    pub(crate) fn apply_block_text(&mut self, text: &str) {
        let block = ai::cut_to_sentence(text);
        if block.trim().is_empty() {
            self.generation_failed("The AI sent an empty block. Retry to ask again.");
            return;
        }
        let Some(run) = self.gen_run.as_ref() else {
            return;
        };
        let joined = append_generated_block(&run.text, &block);
        let (story_id, chapter_id) = (run.story_id.clone(), run.chapter_id.clone());
        let next = run.next + 1;
        let blocks = run.blocks.len();
        let target_words = run.words;
        let planned_blocks = run.planned_blocks;
        let closed = run.closed;
        let written_words = joined.split_whitespace().count();
        if let Some(run) = self.gen_run.as_mut() {
            run.text.clone_from(&joined);
            run.next = next;
        }
        if let Some(chapter) = self
            .library
            .story_mut(&story_id)
            .and_then(|story| story.chapter_mut(&chapter_id))
        {
            chapter.draft = Some(generated_draft(&joined, true));
        }
        self.draft_live = None;
        self.draft_error = None;
        self.mark_dirty();
        match next_generation_step(
            closed,
            next,
            blocks,
            target_words,
            written_words,
            planned_blocks,
        ) {
            NextBlock::Content(index) => {
                if index >= blocks {
                    if let Some(run) = self.gen_run.as_mut() {
                        let number = run.blocks.len() + 1;
                        run.blocks.push(format!(
                            "{number}. Continue the scene from the previous beat."
                        ));
                    }
                }
                self.start_block(index);
            }
            NextBlock::Closing => {
                if let Some(run) = self.gen_run.as_mut() {
                    add_closing_beat(&mut run.blocks);
                    run.closed = true;
                }
                self.start_block(next);
            }
            NextBlock::Done => self.finish_generation(),
        }
    }

    /// Retry the next open block. Without a plan, plan again; when all blocks
    /// are written, start the first one afresh.
    pub(crate) fn resume_generation(&mut self) {
        if generation_is_blocked(self.job.as_ref()) {
            self.notify("Wait for the current reply to finish first.", false);
            return;
        }
        let Some(run) = self.gen_run.as_ref() else {
            self.notify(
                "This draft can no longer be resumed. Delete it and generate the chapter again.",
                false,
            );
            return;
        };
        let (story_id, chapter_id) = (run.story_id.clone(), run.chapter_id.clone());
        let restart = run.blocks.is_empty() || run.next >= run.blocks.len();
        if self
            .library
            .story(&story_id)
            .and_then(|story| story.chapter(&chapter_id))
            .is_none()
        {
            return;
        }
        if !restart {
            let next = self.gen_run.as_ref().map(|run| run.next).unwrap_or(0);
            self.start_block(next);
            return;
        }
        let plan_again = self
            .gen_run
            .as_ref()
            .is_some_and(|run| run.blocks.is_empty());
        if let Some(run) = self.gen_run.as_mut() {
            run.text.clear();
            run.next = 0;
            run.closed = false;
        }
        if let Some(chapter) = self
            .library
            .story_mut(&story_id)
            .and_then(|story| story.chapter_mut(&chapter_id))
        {
            chapter.draft = Some(generated_draft("", false));
        }
        if plan_again {
            self.start_plan();
        } else {
            self.start_block(0);
        }
    }

    /// Delete the chapter itself when its generated draft is discarded, and
    /// bring the generation window back with the last inputs.
    pub(crate) fn remove_generated_chapter(&mut self, story_id: &str, chapter_id: &str) -> bool {
        let Some(story_index) = self
            .library
            .stories
            .iter()
            .position(|story| story.key == story_id)
        else {
            return false;
        };
        if !remove_empty_generated_chapter(&mut self.library.stories[story_index], chapter_id) {
            return false;
        }
        if story_index == self.active_story {
            self.active_chapter = self.library.stories[story_index].open_chapter;
            self.editor_selection = None;
        }
        true
    }

    /// Stop the job but keep every block that was already written.
    pub(crate) fn cancel_generation(&mut self) {
        let Some(run) = self.gen_run.as_ref() else {
            return;
        };
        let belongs = self
            .job
            .as_ref()
            .is_some_and(|job| job.story_id == run.story_id && job.chapter_id == run.chapter_id);
        if belongs {
            // Dropping the job stops the worker now; waiting for a quiet
            // endpoint to answer the cancel flag would leave a dead Stop
            // button on screen.
            if let Some(job) = self.job.take() {
                job.cancel.store(true, Ordering::Relaxed);
            }
        }
        let (story_id, chapter_id) = (run.story_id.clone(), run.chapter_id.clone());
        let finished = run.text.clone();
        self.draft_live = None;
        if let Some(draft) = self
            .library
            .story_mut(&story_id)
            .and_then(|story| story.chapter_mut(&chapter_id))
            .and_then(|chapter| chapter.draft.as_mut())
        {
            draft.text = finished;
            draft.stopped = true;
        }
        self.draft_error = None;
        self.mark_dirty();
        self.notify(
            "Stopping the chapter — the finished blocks are kept.",
            false,
        );
    }

    /// The state a cancelled chapter request leaves behind: the finished
    /// blocks stay as a stopped draft and the half-written block is dropped.
    pub(crate) fn cancelled_generation(&mut self) {
        self.draft_live = None;
        if let Some(run) = self.gen_run.as_ref() {
            let (story_id, chapter_id) = (run.story_id.clone(), run.chapter_id.clone());
            let finished = run.text.clone();
            if let Some(draft) = self
                .library
                .story_mut(&story_id)
                .and_then(|story| story.chapter_mut(&chapter_id))
                .and_then(|chapter| chapter.draft.as_mut())
            {
                draft.text = finished;
                draft.stopped = true;
            }
        }
    }

    /// A failed or empty reply leaves the finished blocks for Retry, never the
    /// partial text of the block that broke.
    pub(crate) fn generation_failed(&mut self, error: impl Into<String>) {
        let error = error.into();
        self.draft_live = None;
        if let Some(run) = self.gen_run.as_ref() {
            let (story_id, chapter_id) = (run.story_id.clone(), run.chapter_id.clone());
            let finished = run.text.clone();
            if let Some(draft) = self
                .library
                .story_mut(&story_id)
                .and_then(|story| story.chapter_mut(&chapter_id))
                .and_then(|chapter| chapter.draft.as_mut())
            {
                draft.text = finished;
                draft.stopped = true;
            }
        }
        self.draft_error = Some(error.clone());
        self.mark_dirty();
        self.notify(error, true);
    }

    fn finish_generation(&mut self) {
        let Some(run) = self.gen_run.as_ref() else {
            return;
        };
        let (story_id, chapter_id) = (run.story_id.clone(), run.chapter_id.clone());
        let finished = run.text.clone();
        self.draft_live = None;
        self.draft_error = None;
        if let Some(draft) = self
            .library
            .story_mut(&story_id)
            .and_then(|story| story.chapter_mut(&chapter_id))
            .and_then(|chapter| chapter.draft.as_mut())
        {
            draft.text = finished;
            draft.stopped = false;
        }
        self.mark_dirty();
        self.notify(
            "Chapter draft ready — review it, then accept or delete.",
            false,
        );
    }
}
