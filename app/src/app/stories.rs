//! Creating, editing and deleting stories, chapters and lore entries, plus the trash.

use super::*;

impl FolioApp {
    pub(crate) fn open_story_editor_for(&mut self, story_id: String) {
        let Some(story) = self.library.story(&story_id) else {
            return;
        };
        self.story_editor_story_id = Some(story_id);
        self.story_title_draft = story.title.clone();
        self.story_premise_draft = story.premise.clone();
        self.story_setup_draft = story.setup.clone();
        self.open_page(Page::StoryDetails);
    }

    pub(crate) fn ask_delete_story(&mut self, story_id: String) {
        let Some(story) = self.library.story(&story_id) else {
            return;
        };
        self.confirm = Some(Confirm::Story {
            story_id,
            title: story.title.clone(),
            chapters: story.chapters.len(),
            lore: story.lore.len(),
        });
        self.story_editor_story_id = None;
    }

    pub(crate) fn edit_chapter(&mut self, story_id: String, chapter_id: String) {
        let Some(chapter) = self
            .library
            .story(&story_id)
            .and_then(|story| story.chapter(&chapter_id))
        else {
            return;
        };
        self.chapter_editor = Some(ChapterDraft {
            story_id,
            chapter_id,
            title: chapter.title.clone(),
            summary: chapter.summary.clone(),
        });
    }

    pub(crate) fn ask_delete_chapter(&mut self, story_id: String, chapter_id: String) {
        let Some(story) = self.library.story(&story_id) else {
            return;
        };
        let Some(number) = story
            .chapters
            .iter()
            .position(|c| c.key.clone() == chapter_id)
        else {
            return;
        };
        let Some(chapter) = story.chapter(&chapter_id) else {
            return;
        };
        self.confirm = Some(Confirm::Chapter {
            story_id,
            chapter_id,
            story_title: story.title.clone(),
            title: chapter.title.clone(),
            number: number + 1,
            words: chapter.words(),
            summarized: chapter.is_summarized(),
        });
    }

    pub(crate) fn ask_delete_lore(&mut self, story_id: String, entry_id: String) {
        let Some(story) = self.library.story(&story_id) else {
            return;
        };
        let Some(entry) = story.lore.iter().find(|e| e.key.clone() == entry_id) else {
            return;
        };
        self.confirm = Some(Confirm::Lore {
            story_id,
            entry_id,
            story_title: story.title.clone(),
            name: entry.name.clone(),
            category: entry.category.clone(),
            description: entry.description.clone(),
            pinned: entry.pinned,
        });
    }

    pub(crate) fn delete_story_now(&mut self, story_id: String) {
        if self
            .job
            .as_ref()
            .is_some_and(|job| job.story_id == story_id)
        {
            self.job = None;
        }
        if self
            .summary_run
            .as_ref()
            .is_some_and(|run| run.story_id == story_id)
        {
            self.summary_run = None;
            self.summary_queue.clear();
            self.summary_batch = None;
            self.generate_after_summaries = false;
        }
        if self
            .draft_live
            .as_ref()
            .is_some_and(|live| live.story_id == story_id)
        {
            self.draft_live = None;
            self.draft_error = None;
        }
        clear_generation_for(&mut self.gen_run, &story_id, "");
        if self
            .chapter_editor
            .as_ref()
            .is_some_and(|draft| draft.story_id == story_id)
        {
            self.chapter_editor = None;
        }
        if self
            .lore_editor
            .as_ref()
            .is_some_and(|draft| draft.story_id == story_id)
        {
            self.lore_editor = None;
        }
        let index = self
            .library
            .stories
            .iter()
            .position(|story| story.key == story_id)
            .unwrap_or(0);
        let Some(story) = self.library.delete_story(&story_id) else {
            self.confirm = None;
            return;
        };
        let title = story.title.clone();
        let trash_id = self.next_trash_id();
        self.trash.push(TrashItem::Story {
            id: trash_id,
            index,
            story,
            deleted_at: crate::model::now_millis(),
        });
        self.active_story = self.library.active_story;
        self.active_chapter = self
            .library
            .stories
            .get(self.active_story)
            .map(|s| s.open_chapter.min(s.chapters.len().saturating_sub(1)))
            .unwrap_or(0);
        self.library.active_story = self.active_story;
        self.editor_selection = None;
        self.confirm = None;
        self.mark_dirty();
        self.notify_deleted(format!("Story “{title}” deleted."), trash_id);
    }

    pub(crate) fn delete_chapter_now(&mut self, story_id: String, chapter_id: String) {
        if self
            .job
            .as_ref()
            .is_some_and(|job| job.chapter_id == chapter_id)
        {
            self.job = None;
        }
        if self
            .summary_run
            .as_ref()
            .is_some_and(|run| run.chapter_id == chapter_id)
        {
            self.summary_run = None;
            self.summary_queue.clear();
            self.summary_batch = None;
            self.generate_after_summaries = false;
        }
        if self
            .draft_live
            .as_ref()
            .is_some_and(|live| live.chapter_id == chapter_id)
        {
            self.draft_live = None;
            self.draft_error = None;
        }
        clear_generation_for(&mut self.gen_run, &story_id, &chapter_id);
        if self
            .chapter_editor
            .as_ref()
            .is_some_and(|draft| draft.chapter_id == chapter_id)
        {
            self.chapter_editor = None;
        }
        let index = self
            .library
            .story(&story_id)
            .and_then(|story| {
                story
                    .chapters
                    .iter()
                    .position(|chapter| chapter.key == chapter_id)
            })
            .unwrap_or(0);
        let story_title = self
            .library
            .story(&story_id)
            .map(|story| story.title.clone())
            .unwrap_or_default();
        let open_in_story = self.library.story_mut(&story_id).and_then(|story| {
            story
                .delete_chapter(&chapter_id)
                .map(|chapter| (story.open_chapter, chapter))
        });
        let Some((open_chapter, chapter)) = open_in_story else {
            self.confirm = None;
            return;
        };
        let title = chapter.title.clone();
        let trash_id = self.next_trash_id();
        self.trash.push(TrashItem::Chapter {
            id: trash_id,
            story_id: story_id.clone(),
            story_title,
            index,
            chapter,
            deleted_at: crate::model::now_millis(),
        });
        if self.story_id() == story_id {
            self.active_chapter = open_chapter;
        }
        self.editor_selection = None;
        self.confirm = None;
        self.mark_dirty();
        self.notify_deleted(format!("Chapter “{title}” deleted."), trash_id);
    }

    pub(crate) fn delete_lore_now(&mut self, story_id: String, entry_id: String) {
        if self
            .lore_editor
            .as_ref()
            .and_then(|draft| draft.entry_id.as_deref())
            == Some(entry_id.as_str())
        {
            self.lore_editor = None;
        }
        let Some(story) = self.library.story(&story_id) else {
            self.confirm = None;
            return;
        };
        let story_title = story.title.clone();
        let index = story
            .lore
            .iter()
            .position(|entry| entry.key == entry_id)
            .unwrap_or(0);
        let Some(entry) = self
            .library
            .story_mut(&story_id)
            .and_then(|story| story.delete_lore(&entry_id))
        else {
            self.confirm = None;
            return;
        };
        let name = entry.name.clone();
        let trash_id = self.next_trash_id();
        self.trash.push(TrashItem::Lore {
            id: trash_id,
            story_id,
            story_title,
            index,
            entry,
            deleted_at: crate::model::now_millis(),
        });
        self.confirm = None;
        self.mark_dirty();
        self.notify_deleted(format!("Lore entry “{name}” deleted."), trash_id);
    }

    /// Empty this chapter's brainstorm. The chapter text, its summary and the
    /// lorebook are untouched; only the conversation and its memory go.
    pub(crate) fn clear_chat_now(&mut self, story_id: String, chapter_id: String) {
        if let Some(chapter) = self
            .library
            .story_mut(&story_id)
            .and_then(|story| story.chapter_mut(&chapter_id))
        {
            clear_chapter_chat(chapter);
        }
        self.confirm = None;
        self.clear_assistant();
        self.mark_dirty();
        self.notify("Conversation cleared.", false);
    }

    /// Remove the newest line of this chapter's conversation. Only ever one
    /// entry, so the author can walk back step by step; the condensed memory
    /// and the chapter itself stay untouched.
    pub(crate) fn pop_chat_entry(&mut self, story_id: &str, chapter_id: &str) {
        let popped = self
            .library
            .story_mut(story_id)
            .and_then(|story| story.chapter_mut(chapter_id))
            .and_then(pop_last_message);
        let Some(message) = popped else {
            return;
        };
        // The question behind a waiting proposal is gone, so the proposal is too.
        if message.role == "user" && message.text.trim() == self.assistant_ask.trim() {
            self.clear_assistant();
        }
        self.scroll_chat = true;
        self.chat_follow = true;
        self.mark_dirty();
        self.notify("Last entry removed.", false);
    }

    pub(crate) fn restore_trash(&mut self, trash_id: u64) {
        let Some(position) = self.trash.iter().position(|item| item.id() == trash_id) else {
            return;
        };
        if let Some(story_id) = self.trash[position].story_id() {
            if self.library.story(story_id).is_none() {
                self.notify(
                    "The story this belonged to is still deleted. Put the story back first.",
                    true,
                );
                return;
            }
        }
        let item = self.trash.remove(position);
        match item {
            TrashItem::Story { index, story, .. } => {
                let open_chapter = story.open_chapter;
                let title = story.title.clone();
                let at = self.library.insert_story(index, story);
                self.active_story = at;
                self.library.active_story = self.active_story;
                self.active_chapter = self.library.stories[self.active_story]
                    .chapters
                    .len()
                    .saturating_sub(1)
                    .min(open_chapter);
                self.editor_selection = None;
                self.mark_dirty();
                self.notify(format!("Story “{title}” put back."), false);
            }
            TrashItem::Chapter {
                story_id,
                index,
                chapter,
                ..
            } => {
                let title = chapter.title.clone();
                if let Some(story) = self.library.story_mut(&story_id) {
                    let at = story.insert_chapter(index, chapter);
                    story.open_chapter = at;
                    if self.story_id() == story_id {
                        self.active_chapter = at;
                    }
                    self.editor_selection = None;
                    self.mark_dirty();
                    self.notify(format!("Chapter “{title}” put back."), false);
                }
            }
            TrashItem::Lore {
                story_id,
                index,
                entry,
                ..
            } => {
                let name = entry.name.clone();
                if let Some(story) = self.library.story_mut(&story_id) {
                    story.insert_lore(index, entry);
                    self.mark_dirty();
                    self.notify(format!("Lore entry “{name}” put back."), false);
                }
            }
        }
    }

    /// Remove everything in the bin for good. There is no Undo afterwards.
    /// The covers go only after the empty bin is durably on disk, and never
    /// when a book still open in the library uses the same cover.
    pub(crate) fn empty_trash_now(&mut self) {
        let count = self.trash.len();
        let old_trash = std::mem::take(&mut self.trash);
        self.confirm = None;
        if self.store.is_none() {
            self.trash = old_trash;
            self.notify(
                "The bin could not be emptied: the data folder is not open.",
                true,
            );
            return;
        }
        // A delete notice that is still up would offer an Undo for an item that
        // may no longer exist.
        self.toast = None;
        self.mark_dirty();
        self.save_now();
        if self.dirty {
            self.trash = old_trash;
            if self
                .toast
                .as_ref()
                .is_none_or(|toast| !toast.error)
            {
                self.notify("The bin could not be emptied; it was left as it was.", true);
            }
            return;
        }
        let live_covers: HashSet<String> = self
            .library
            .stories
            .iter()
            .map(|story| cover_key(&story.cover))
            .filter(|cover| !cover.is_empty())
            .collect();
        let mut covers: Vec<String> = Vec::new();
        for item in &old_trash {
            if let TrashItem::Story { story, .. } = item {
                let file = cover_name(&story.cover);
                if !file.is_empty()
                    && !live_covers.contains(&cover_key(&file))
                    && !covers.iter().any(|candidate| cover_key(candidate) == cover_key(&file))
                {
                    covers.push(file);
                }
            }
        }
        let cover_dir = self
            .cover_dir
            .clone()
            .or_else(|| self.store.as_ref().map(|store| store.dir().to_path_buf()));
        if let Some(dir) = cover_dir {
            for file in covers {
                let _ = crate::model::remove_cover(&dir, &file);
                self.cover_textures.remove(&file);
            }
        }
        self.notify(
            format!("Bin emptied. {} removed.", plural(count, "item", "items")),
            false,
        );
    }

    pub(crate) fn edit_lore(&mut self, entry_id: Option<String>) {
        let Some(story) = self.library.stories.get(self.active_story) else {
            return;
        };
        let story_id = story.key.clone();
        let entry = entry_id
            .as_deref()
            .and_then(|id| story.lore.iter().find(|entry| entry.key == id));
        self.lore_editor = Some(LoreDraft {
            story_id,
            entry_id,
            name: entry.map(|e| e.name.clone()).unwrap_or_default(),
            category: entry
                .map(|e| e.category.clone())
                .unwrap_or_else(|| "Character".to_string()),
            aliases: entry.map(|e| e.aliases.clone()).unwrap_or_default(),
            triggers: entry.map(|e| e.triggers.clone()).unwrap_or_default(),
            description: entry.map(|e| e.description.clone()).unwrap_or_default(),
            pinned: entry.map(|e| e.pinned).unwrap_or(false),
            invented: entry.map(|e| e.invented).unwrap_or(false),
        });
    }

    pub(crate) fn create_story(&mut self) {
        let title = if self.new_story_title.trim().is_empty() {
            "Untitled story".to_string()
        } else {
            self.new_story_title.trim().to_string()
        };
        let created_at = crate::model::now_millis();
        let used: HashSet<String> = self
            .library
            .stories
            .iter()
            .map(|story| story.key.clone())
            .filter(|key| !key.is_empty())
            .collect();
        let story_key = crate::model::unique_story_key(&title, created_at, &used);
        let story = Story {
            key: story_key,
            created_at,
            next_chapter: 1,
            next_lore: 1,
            title,
            premise: self.new_story_premise.trim().to_string(),
            setup: StorySetup {
                house_rules: self.new_story_setup.house_rules.trim().to_string(),
                ..self.new_story_setup.clone()
            },
            cover: String::new(),
            chapters: Vec::new(),
            lore: Vec::new(),
            chat: Vec::new(),
            open_chapter: 0,
        };
        self.library.stories.push(story);
        self.active_story = self.library.stories.len() - 1;
        self.active_chapter = 0;
        self.library.active_story = self.active_story;
        self.new_story_title.clear();
        self.new_story_premise.clear();
        self.new_story_setup = StorySetup::default();
        self.open_page(Page::Write);
        self.mark_dirty();
        self.notify(
            "New story created. Add the first chapter or let the AI generate it.",
            false,
        );
    }

    pub(crate) fn create_chapter(&mut self) {
        let Some(story) = self.library.stories.get(self.active_story) else {
            self.new_chapter_open = false;
            return;
        };
        let count = story.chapters.len() + 1;
        let title = if self.new_chapter_title.trim().is_empty() {
            format!("Chapter {count}")
        } else {
            self.new_chapter_title.trim().to_string()
        };
        let story_key = story.key.clone();
        let number = story.next_chapter.max(1);
        let key = crate::model::chapter_key(&story_key, number);
        if let Some(story) = self.library.stories.get_mut(self.active_story) {
            story.chapters.push(Chapter {
                key,
                title,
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
            });
            story.next_chapter = number.saturating_add(1);
            let index = story.chapters.len() - 1;
            story.open_chapter = index;
            self.active_chapter = index;
        }
        self.new_chapter_open = false;
        self.new_chapter_title.clear();
        self.mark_dirty();
    }
}

/// What opening the bin found. `unbacked` means the file was damaged or
/// unreadable and could not be moved aside; it must be kept before any fresh
/// bin is written.
#[derive(Default)]
pub(crate) struct LoadedTrash {
    pub items: Vec<TrashItem>,
    pub warnings: Vec<String>,
    pub unbacked: bool,
    /// One past the highest id in the file as read, before stale entries are
    /// dropped. A later delete must not reuse an id still on disk.
    pub next_id: u64,
}

/// The bin lives beside the books, so a confirmed delete can be undone after a
/// restart too. A missing bin file means an empty bin; a broken or unreadable
/// one is kept as `trash.json.broken-*` and reported instead of being treated
/// as empty and overwritten.
pub(crate) fn load_trash(dir: &Path, library: &Library) -> LoadedTrash {
    let path = dir.join("trash.json");
    let mut loaded = LoadedTrash::default();
    let items = match crate::model::read_text(&path) {
        Ok(text) => match serde_json::from_str::<Vec<TrashItem>>(&text) {
            Ok(items) => items,
            Err(error) => {
                let backup = crate::model::keep_damaged(&path);
                loaded.unbacked = backup.is_none();
                loaded.warnings.push(format!(
                    "trash.json could not be read: {error}. It was kept as {}.",
                    backup
                        .map(|backup| backup.display().to_string())
                        .unwrap_or_else(|| path.display().to_string())
                ));
                Vec::new()
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            let backup = crate::model::keep_damaged(&path);
            loaded.unbacked = backup.is_none();
            loaded.warnings.push(format!(
                "trash.json could not be read: {error}. It was kept as {}.",
                backup
                    .map(|backup| backup.display().to_string())
                    .unwrap_or_else(|| path.display().to_string())
            ));
            Vec::new()
        }
    };
    loaded.next_id = items
        .iter()
        .map(|item| item.id().saturating_add(1))
        .max()
        .unwrap_or(1);
    // A save that stopped between writing the books and writing the final bin
    // leaves both copies behind. When the item is already back in the library,
    // the live copy wins and the stale bin entry is dropped.
    loaded.items = items
        .into_iter()
        .filter(|item| !already_restored(item, library))
        .collect();
    loaded
}

/// Keep a bin file that could not be read at startup aside once it is free.
/// Until then the caller must not write a fresh bin over it.
pub(crate) fn keep_unbacked_trash(dir: &Path) -> Result<(), String> {
    let path = dir.join("trash.json");
    if !path.exists() {
        return Ok(());
    }
    if crate::model::keep_damaged(&path).is_some() {
        return Ok(());
    }
    Err(format!(
        "trash.json could not be read and could not be kept aside at {}.",
        path.display()
    ))
}

fn already_restored(item: &TrashItem, library: &Library) -> bool {
    match item {
        TrashItem::Story { story, .. } => library
            .story(&story.key)
            .is_some_and(|live| live.created_at == story.created_at),
        TrashItem::Chapter {
            story_id, chapter, ..
        } => library
            .story(story_id)
            .is_some_and(|story| story.chapter(&chapter.key).is_some()),
        TrashItem::Lore {
            story_id, entry, ..
        } => library
            .story(story_id)
            .is_some_and(|story| story.lore.iter().any(|candidate| candidate.key == entry.key)),
    }
}

/// The bare file name a story's cover field points at inside `stories\`.
fn cover_name(cover: &str) -> String {
    Path::new(cover.trim())
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string()
}

fn cover_key(cover: &str) -> String {
    let name = cover_name(cover);
    #[cfg(windows)]
    {
        name.to_lowercase()
    }
    #[cfg(not(windows))]
    {
        name
    }
}

fn trash_text(trash: &[TrashItem]) -> Result<String, String> {
    serde_json::to_string_pretty(trash)
        .map_err(|error| format!("The trash could not be prepared: {error}"))
}

fn write_trash_text(dir: &Path, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|error| format!("The data folder could not be created: {error}"))?;
    let path = dir.join("trash.json");
    crate::model::write_atomic(&path, text)
        .map_err(|error| format!("The trash could not be saved: {error}"))
}

/// Read what is on disk right now; a damaged file is kept aside first. Fails
/// when the file is damaged or unreadable and cannot be kept, so nothing may
/// overwrite it.
fn same_trash_item(left: &TrashItem, right: &TrashItem) -> bool {
    match (
        serde_json::to_string(left),
        serde_json::to_string(right),
    ) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

fn read_existing_trash(dir: &Path) -> Result<Vec<TrashItem>, String> {
    let path = dir.join("trash.json");
    match crate::model::read_text(&path) {
        Ok(text) => match serde_json::from_str::<Vec<TrashItem>>(&text) {
            Ok(items) => Ok(items),
            Err(error) => {
                if crate::model::keep_damaged(&path).is_none() {
                    return Err(format!(
                        "trash.json is damaged ({error}) and could not be kept aside at {}.",
                        path.display()
                    ));
                }
                Ok(Vec::new())
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => {
            if crate::model::keep_damaged(&path).is_none() {
                return Err(format!(
                    "trash.json could not be read ({error}) and could not be kept aside at {}.",
                    path.display()
                ));
            }
            Ok(Vec::new())
        }
    }
}

/// Put every item that is in memory and not yet in `trash.json` there before
/// the books are saved. A deleted book may only lose its file after its copy
/// in the bin is safely on disk.
pub(crate) fn protect_trash_for_save(dir: &Path, trash: &[TrashItem]) -> Result<(), String> {
    if trash.is_empty() {
        return Ok(());
    }
    let mut merged = read_existing_trash(dir)?;
    let mut changed = false;
    for item in trash {
        match merged.iter().position(|existing| existing.id() == item.id()) {
            Some(position) => {
                // An id alone is not proof the copy on disk is this item: a
                // restored book could have been deleted again with a stale id
                // left in the bin. Keep the newer copy on disk.
                if !same_trash_item(&merged[position], item) {
                    merged[position] = item.clone();
                    changed = true;
                }
            }
            None => {
                merged.push(item.clone());
                changed = true;
            }
        }
    }
    if !changed {
        return Ok(());
    }
    let text = trash_text(&merged)?;
    write_trash_text(dir, &text)
}

/// Write the bin as the window holds it. A damaged or unreadable file is kept
/// aside first; the error travels back to the author instead of being ignored.
pub(crate) fn save_trash(dir: &Path, trash: &[TrashItem]) -> Result<(), String> {
    let path = dir.join("trash.json");
    let text = trash_text(trash)?;
    match crate::model::read_text(&path) {
        Ok(existing) => {
            if serde_json::from_str::<Vec<TrashItem>>(&existing).is_err() {
                if crate::model::keep_damaged(&path).is_none() {
                    return Err(format!(
                        "trash.json is damaged and could not be kept aside at {}.",
                        path.display()
                    ));
                }
            } else if existing == text {
                return Ok(());
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            if crate::model::keep_damaged(&path).is_none() {
                return Err(format!(
                    "trash.json could not be read ({error}) and could not be kept aside at {}.",
                    path.display()
                ));
            }
        }
    }
    write_trash_text(dir, &text)
}
