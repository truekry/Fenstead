//! The library: every story, the settings and the next free id.

use super::*;
use std::collections::HashSet;

#[derive(Clone, Serialize, Deserialize)]
pub struct Library {
    pub stories: Vec<Story>,
    #[serde(default)]
    pub settings: AiSettings,
    #[serde(default)]
    pub active_story: usize,
    /// Path of the installed font used for the story text. Empty means the
    /// system serif Folio finds by default; Folio ships no font of its own.
    #[serde(default)]
    pub writing_font: String,
    /// Size of the chapter text in points, chosen with the type bar.
    #[serde(default = "default_writing_size")]
    pub writing_size: f32,
    /// Where the last export went, so the next one starts there.
    #[serde(default)]
    pub export_dir: String,
    /// True for one PDF of the whole story, false for one text file per chapter.
    #[serde(default = "yes")]
    pub export_pdf: bool,
    /// True for one Word document of the whole story.
    #[serde(default)]
    pub export_docx: bool,
    /// True for one EPUB book of the whole story.
    #[serde(default)]
    pub export_epub: bool,
    /// The look last chosen in the settings. Older files have none and open in
    /// Paper, the look 0.1.1 shipped.
    #[serde(default)]
    pub look: crate::theme::Look,
}

impl Library {
    /// A real first start: no books, no sample stories.
    pub fn empty() -> Self {
        Self {
            stories: Vec::new(),
            settings: AiSettings::default(),
            active_story: 0,
            writing_font: String::new(),
            writing_size: DEFAULT_WRITING_SIZE,
            export_dir: String::new(),
            export_pdf: true,
            export_docx: false,
            export_epub: false,
            look: crate::theme::Look::Paper,
        }
    }

    pub fn sample() -> Self {
        let mut library = Self {
            stories: vec![sample_lantern_coast(), sample_orchard()],
            settings: AiSettings::default(),
            active_story: 0,
            writing_font: String::new(),
            writing_size: DEFAULT_WRITING_SIZE,
            export_dir: String::new(),
            export_pdf: true,
            export_docx: false,
            export_epub: false,
            look: crate::theme::Look::Paper,
        };
        ensure_library_keys(&mut library);
        library
    }

    pub fn story(&self, key: &str) -> Option<&Story> {
        self.stories.iter().find(|story| story.key == key)
    }

    /// Move a story-wide conversation from an older library into the chapter
    /// that was open at the time, so every chapter has its own from now on.
    pub fn adopt_story_chats(&mut self) {
        for story in &mut self.stories {
            if story.chat.is_empty() {
                continue;
            }
            let open = story
                .open_chapter
                .min(story.chapters.len().saturating_sub(1));
            match story.chapters.get_mut(open) {
                Some(chapter) if chapter.chat.is_empty() => {
                    chapter.chat = std::mem::take(&mut story.chat);
                }
                _ => story.chat.clear(),
            }
        }
    }

    pub fn story_mut(&mut self, key: &str) -> Option<&mut Story> {
        self.stories.iter_mut().find(|story| story.key == key)
    }

    pub fn total_words(&self) -> u64 {
        self.stories
            .iter()
            .map(|s| s.chapters.iter().map(|c| c.words() as u64).sum::<u64>())
            .sum()
    }

    /// Remove a whole story (chapters, lorebook and notes) by id. The same
    /// story stays open when another one was deleted.
    pub fn delete_story(&mut self, story_key: &str) -> Option<Story> {
        let index = self
            .stories
            .iter()
            .position(|story| story.key == story_key)?;
        let story = self.stories.remove(index);
        if index < self.active_story {
            self.active_story -= 1;
        }
        if self.active_story >= self.stories.len() {
            self.active_story = self.stories.len().saturating_sub(1);
        }
        Some(story)
    }

    /// Put a deleted story back where it was, returning its new index. If its
    /// key has been taken since, the restored book gets a fresh key so the two
    /// never write to the same file.
    pub fn insert_story(&mut self, index: usize, mut story: Story) -> usize {
        let used: HashSet<String> = self
            .stories
            .iter()
            .map(|candidate| candidate.key.clone())
            .filter(|key| !key.is_empty())
            .collect();
        if !is_story_key(&story.key) || used.contains(&story.key) {
            rekey_story(&mut story, &used);
        }
        let at = index.min(self.stories.len());
        self.stories.insert(at, story);
        at
    }
}

pub(crate) fn one() -> u64 {
    1
}

pub(crate) fn yes() -> bool {
    true
}

/// The size the chapter text has always had; the type bar can change it.
pub const DEFAULT_WRITING_SIZE: f32 = 17.5;

pub(crate) fn default_writing_size() -> f32 {
    DEFAULT_WRITING_SIZE
}
