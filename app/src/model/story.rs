//! Story, chapter and draft data, and the fingerprint that notices an edit.

use super::*;
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunFormat {
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub underline: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormatRun {
    pub start: usize, // char index, inclusive
    pub end: usize,   // char index, exclusive
    #[serde(flatten)]
    pub format: RunFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatAttr {
    Bold,
    Italic,
    Underline,
}

impl RunFormat {
    pub fn has(self, attr: FormatAttr) -> bool {
        match attr {
            FormatAttr::Bold => self.bold,
            FormatAttr::Italic => self.italic,
            FormatAttr::Underline => self.underline,
        }
    }

    pub fn toggled(self, attr: FormatAttr) -> Self {
        let mut next = self;
        match attr {
            FormatAttr::Bold => next.bold = !next.bold,
            FormatAttr::Italic => next.italic = !next.italic,
            FormatAttr::Underline => next.underline = !next.underline,
        }
        next
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PointOfView {
    First,
    Second,
    #[default]
    ThirdLimited,
    ThirdOmniscient,
}

impl PointOfView {
    pub const ALL: [PointOfView; 4] = [
        PointOfView::First,
        PointOfView::Second,
        PointOfView::ThirdLimited,
        PointOfView::ThirdOmniscient,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PointOfView::First => "First Person",
            PointOfView::Second => "Second Person",
            PointOfView::ThirdLimited => "Third (Limited)",
            PointOfView::ThirdOmniscient => "Third (Omniscient)",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PointOfView::First => {
                "Closest to one character's head. Strongest interiority, weakest at showing the room."
            }
            PointOfView::Second => {
                "Casts you as the protagonist directly. Immersive, and unusual enough that weaker models drift out of it."
            }
            PointOfView::ThirdLimited => {
                "One viewpoint at a time, nothing it could not see. The conventional choice, and the safest."
            }
            PointOfView::ThirdOmniscient => {
                "The narration sees the whole board. Good for sprawling casts, at the cost of some mystery."
            }
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            PointOfView::First => {
                "First person. Stay inside one character's head; show only what they perceive, think and feel."
            }
            PointOfView::Second => {
                "Second person. Address the protagonist as \"you\" and keep the reader inside that role."
            }
            PointOfView::ThirdLimited => {
                "Third person limited. One viewpoint at a time; nothing it could not see or know."
            }
            PointOfView::ThirdOmniscient => {
                "Third person omniscient. The narration may enter any character's mind and see the wider scene."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProseStyle {
    #[default]
    Invisible,
    Literary,
    Cinematic,
    DryLean,
    Pulp,
}

impl ProseStyle {
    pub const ALL: [ProseStyle; 5] = [
        ProseStyle::Invisible,
        ProseStyle::Literary,
        ProseStyle::Cinematic,
        ProseStyle::DryLean,
        ProseStyle::Pulp,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProseStyle::Invisible => "Invisible",
            ProseStyle::Literary => "Literary",
            ProseStyle::Cinematic => "Cinematic",
            ProseStyle::DryLean => "Dry & Lean",
            ProseStyle::Pulp => "Pulp",
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            ProseStyle::Invisible => {
                "Invisible prose: plain, transparent sentences that never draw attention to themselves."
            }
            ProseStyle::Literary => {
                "Literary prose: precise, layered sentences with a strong and deliberate voice."
            }
            ProseStyle::Cinematic => {
                "Cinematic prose: concrete images and movement, as if the scene were on screen."
            }
            ProseStyle::DryLean => {
                "Dry and lean prose: short sentences, no ornament, only what the story needs."
            }
            ProseStyle::Pulp => {
                "Pulp prose: fast, punchy and vivid, with momentum on every page."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tense {
    #[default]
    Past,
    Present,
}

impl Tense {
    pub const ALL: [Tense; 2] = [Tense::Past, Tense::Present];

    pub fn label(self) -> &'static str {
        match self {
            Tense::Past => "Past",
            Tense::Present => "Present",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Tense::Past => {
                "What almost every novel does, and what models are steadiest at holding."
            }
            Tense::Present => "More immediate, and it pairs naturally with second person.",
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            Tense::Past => "Past tense.",
            Tense::Present => "Present tense.",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentRating {
    Sfw,
    Mature,
    #[default]
    Explicit,
}

impl ContentRating {
    pub const ALL: [ContentRating; 3] = [
        ContentRating::Sfw,
        ContentRating::Mature,
        ContentRating::Explicit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ContentRating::Sfw => "SFW",
            ContentRating::Mature => "Mature",
            ContentRating::Explicit => "Explicit",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ContentRating::Sfw => {
                "Nothing graphic. Violence stays off-camera and intimacy fades out."
            }
            ContentRating::Mature => "Hard subject matter on the page, sex still cut away from.",
            ContentRating::Explicit => {
                "Adult fiction with nothing withheld, and no plot armor for anyone."
            }
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            ContentRating::Sfw => {
                "Content rating SFW: nothing graphic; violence stays off-camera and intimacy fades out."
            }
            ContentRating::Mature => {
                "Content rating Mature: hard subject matter may appear on the page; sex is cut away from."
            }
            ContentRating::Explicit => {
                "Content rating Explicit: adult fiction with nothing withheld and no plot armor."
            }
        }
    }
}

/// How the story is told. It travels with the premise in every prose prompt.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StorySetup {
    #[serde(default)]
    pub point_of_view: PointOfView,
    #[serde(default)]
    pub prose_style: ProseStyle,
    #[serde(default)]
    pub tense: Tense,
    #[serde(default)]
    pub content_rating: ContentRating,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub house_rules: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Story {
    /// Short, story-scoped key, e.g. `A43K`. This is the story's identifier.
    #[serde(default)]
    pub key: String,
    /// UTC milliseconds when the story was first created (0 for old files).
    #[serde(default)]
    pub created_at: u64,
    /// Next chapter number for `key-001`, `key-002`, ...
    #[serde(default = "one_u32")]
    pub next_chapter: u32,
    /// Next lore number for `key-L001`, `key-L002`, ...
    #[serde(default = "one_u32")]
    pub next_lore: u32,
    pub title: String,
    #[serde(default)]
    pub premise: String,
    #[serde(default)]
    pub setup: StorySetup,
    /// Cover image next to the book, e.g. `A43K.cover.jpg`; empty means none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cover: String,
    #[serde(default)]
    pub chapters: Vec<Chapter>,
    #[serde(default)]
    pub lore: Vec<LoreEntry>,
    /// Libraries from before chapters had their own conversation kept one
    /// story-wide. It is moved to the open chapter when the library is loaded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chat: Vec<ChatMessage>,
    #[serde(default)]
    pub open_chapter: usize,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Chapter {
    /// The chapter's identifier, e.g. `A43K-001`.
    #[serde(default)]
    pub key: String,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub summary_source: String,
    #[serde(default)]
    pub summary_body_len: usize,
    /// Fingerprint of the body the summary was written from. Older libraries
    /// have no fingerprint, so a length check stands in for them.
    #[serde(default)]
    pub summary_body_hash: u64,
    /// The conversation with the AI about this chapter, and nothing else.
    #[serde(default)]
    pub chat: Vec<ChatMessage>,
    /// What the oldest turns of that conversation said, once they had to give
    /// up their place to keep the context window from filling up.
    #[serde(default)]
    pub chat_summary: String,
    /// The author's note for the next stretch of prose. Empty means the model
    /// decides on its own; it is cleared once a draft is accepted.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub steering: String,
    /// A prose draft waiting under the chapter. `body` stays untouched until
    /// the author accepts it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft: Option<Draft>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formats: Vec<FormatRun>,
}

/// One pending AI suggestion, kept as data so it survives a restart.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    /// "continue" or "rewrite".
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub text: String,
    /// The character range the draft replaces, only for rewrites.
    #[serde(default)]
    pub range: Option<(usize, usize)>,
    /// The passage as it stood when the draft was requested, so a rewrite can
    /// notice that the text moved underneath it.
    #[serde(default)]
    pub source: Option<String>,
    /// The chapter as it was when the request started.
    #[serde(default)]
    pub base_len: usize,
    #[serde(default)]
    pub base_hash: u64,
    /// The author stopped the stream before the model was done.
    #[serde(default)]
    pub stopped: bool,
}

/// A small, fast fingerprint of the chapter text. It lets Folio notice a real
/// edit even when the new wording happens to be the same length as the old.
pub fn content_hash(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub text: String,
    #[serde(default)]
    pub demo: bool,
}

impl Story {
    pub fn words(&self) -> usize {
        self.chapters.iter().map(Chapter::words).sum()
    }

    pub fn chapter(&self, key: &str) -> Option<&Chapter> {
        self.chapters.iter().find(|chapter| chapter.key == key)
    }

    pub fn chapter_mut(&mut self, key: &str) -> Option<&mut Chapter> {
        self.chapters.iter_mut().find(|chapter| chapter.key == key)
    }

    /// Remove one chapter, keeping the rest of the story intact and the same
    /// chapter open when a different one was deleted.
    pub fn delete_chapter(&mut self, chapter_key: &str) -> Option<Chapter> {
        let index = self
            .chapters
            .iter()
            .position(|chapter| chapter.key == chapter_key)?;
        let chapter = self.chapters.remove(index);
        if index < self.open_chapter {
            self.open_chapter -= 1;
        }
        self.open_chapter = self.open_chapter.min(self.chapters.len().saturating_sub(1));
        Some(chapter)
    }

    /// Put a deleted chapter back where it was, returning its new index.
    pub fn insert_chapter(&mut self, index: usize, mut chapter: Chapter) -> usize {
        if chapter.key.is_empty()
            || self
                .chapters
                .iter()
                .any(|candidate| candidate.key == chapter.key)
        {
            rekey_chapter(self, &mut chapter);
        }
        let at = index.min(self.chapters.len());
        self.chapters.insert(at, chapter);
        at
    }

    /// Remove one lorebook entry, keeping the rest of the book intact.
    pub fn delete_lore(&mut self, entry_key: &str) -> Option<LoreEntry> {
        let index = self.lore.iter().position(|entry| entry.key == entry_key)?;
        Some(self.lore.remove(index))
    }

    /// Put a deleted lorebook entry back where it was, returning its new index.
    pub fn insert_lore(&mut self, index: usize, mut entry: LoreEntry) -> usize {
        if entry.key.is_empty()
            || self
                .lore
                .iter()
                .any(|candidate| candidate.key == entry.key)
        {
            rekey_lore(self, &mut entry);
        }
        let at = index.min(self.lore.len());
        self.lore.insert(at, entry);
        at
    }

    /// Lore that is either pinned or mentioned in the text.
    pub fn lore_for_text<'a>(&'a self, text: &str) -> Vec<&'a LoreEntry> {
        let haystack = text.to_lowercase();
        self.lore
            .iter()
            .filter(|entry| entry.pinned || entry.matches(&haystack))
            .collect()
    }

    pub fn mentioned_lore<'a>(&'a self, text: &str) -> Vec<&'a LoreEntry> {
        let haystack = text.to_lowercase();
        self.lore
            .iter()
            .filter(|entry| entry.matches(&haystack))
            .collect()
    }

    /// Where the "recent" summaries begin: everything before this index is
    /// condensed into the story-so-far block instead of being sent as itself.
    pub fn recent_start(&self, position: usize, window: usize) -> usize {
        position.saturating_sub(window).min(self.chapters.len())
    }

    /// The earlier chapters whose own summaries still travel one by one.
    pub fn recent_summaries(&self, position: usize, window: usize) -> Vec<&Chapter> {
        let start = self.recent_start(position, window);
        let end = position.min(self.chapters.len());
        self.chapters[start.min(end)..end]
            .iter()
            .filter(|chapter| chapter.is_summarized())
            .collect()
    }

    /// Everything older than the recent window, folded into one block so a long
    /// book does not send twenty summaries where a paragraph will do. Every
    /// chapter keeps a share of the budget, so none of them disappears.
    pub fn story_so_far(&self, position: usize, window: usize, budget: usize) -> String {
        let end = self.recent_start(position, window);
        let summaries: Vec<&Chapter> = self.chapters[..end]
            .iter()
            .filter(|chapter| chapter.is_summarized())
            .collect();
        if summaries.is_empty() {
            return String::new();
        }
        let share = (budget / summaries.len()).saturating_sub(1);
        summaries
            .iter()
            .map(|chapter| memory_excerpt(chapter.summary.trim(), share))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Earlier chapters that would otherwise be missing from the AI's memory.
    /// Outside the window a stale summary also counts as missing, because the
    /// story-so-far block is built from it.
    pub fn chapters_needing_summary(&self, position: usize, window: usize) -> Vec<&Chapter> {
        let end = position.min(self.chapters.len());
        let window_start = self.recent_start(end, window);
        self.chapters[..end]
            .iter()
            .enumerate()
            .filter(|(index, chapter)| {
                if chapter.words() == 0 {
                    return false;
                }
                if !chapter.is_summarized() {
                    return true;
                }
                // A summary inside the window is sent as itself, so a stale one
                // is still usable; outside the window it feeds the recap.
                *index < window_start && chapter.summary_is_stale()
            })
            .map(|(_, chapter)| chapter)
            .collect()
    }
}

/// Shorten to at most `max` characters, ending on a word boundary if it can.
pub(crate) fn memory_excerpt(text: &str, bytes: usize) -> String {
    if text.len() <= bytes {
        return text.to_owned();
    }
    if bytes < 7 {
        return String::new();
    }
    let half = (bytes - 3) / 2;
    format!(
        "{}…{}",
        &text[..text.floor_char_boundary(half)],
        &text[text.ceil_char_boundary(text.len() - half)..]
    )
}

pub(crate) fn clip(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max).collect();
    match cut.rfind(' ') {
        Some(at) if at > max / 2 => format!("{}…", cut[..at].trim_end()),
        _ => format!("{}…", cut.trim_end()),
    }
}

impl Chapter {
    pub fn words(&self) -> usize {
        self.body.split_whitespace().count()
    }

    pub fn is_summarized(&self) -> bool {
        !self.summary.trim().is_empty()
    }

    /// A summary written from a stopped run: real text, but only the blocks
    /// that had finished when the author pressed Stop.
    pub fn is_partial_summary(&self) -> bool {
        self.is_summarized() && self.summary_source == "partial"
    }

    pub fn summary_is_stale(&self) -> bool {
        if !self.is_summarized() {
            return false;
        }
        if self.summary_body_hash != 0 {
            return self.summary_body_hash != content_hash(&self.body);
        }
        let body_len = self.body.chars().count();
        let drift = (body_len as i64 - self.summary_body_len as i64).abs();
        drift > 40
    }

    pub fn summary_state(&self) -> &'static str {
        if !self.is_summarized() {
            "not summarized"
        } else if self.is_partial_summary() {
            "partial summary"
        } else if self.summary_is_stale() {
            "summary needs refreshing"
        } else {
            "summary ready"
        }
    }

    /// Rough token count of this chapter's conversation, using the same
    /// four-characters-per-token estimate as the request budget.
    pub fn conversation_tokens(&self) -> usize {
        let turns: usize = self
            .chat
            .iter()
            .map(|message| message.text.chars().count() / 4 + 8)
            .sum();
        turns + self.chat_summary.chars().count() / 4
    }

    /// Fold the oldest turns into a short memory until the conversation fits
    /// `budget` tokens. The newest turns always stay verbatim; when the memory
    /// itself grows too long its oldest part fades. Returns true when a turn
    /// moved, so the caller can save the library.
    pub fn compact_conversation(&mut self, budget: usize) -> bool {
        let mut moved = false;
        while self.conversation_tokens() > budget && self.chat.len() > 2 {
            let message = self.chat.remove(0);
            let line = clip(message.text.trim(), 200);
            if !line.is_empty() {
                let who = if message.role == "user" {
                    "Author"
                } else {
                    "Partner"
                };
                if !self.chat_summary.is_empty() {
                    self.chat_summary.push(' ');
                }
                self.chat_summary.push_str(&format!("{who}: {line}"));
            }
            moved = true;
        }
        if self.chat_summary.chars().count() > CHAT_MEMORY_CHARS {
            let chars: Vec<char> = self.chat_summary.chars().collect();
            let mut from = chars.len() - CHAT_MEMORY_CHARS;
            // Start at a word so the memory does not open mid-sentence.
            while from < chars.len() && !chars[from].is_whitespace() {
                from += 1;
            }
            self.chat_summary =
                format!("…{}", chars[from..].iter().collect::<String>().trim_start());
        }
        moved
    }

    pub fn set_body(&mut self, new_body: String) {
        if self.body == new_body {
            return;
        }
        let old = self.body.clone();
        adjust_formats(&mut self.formats, &old, &new_body);
        self.body = new_body;
        normalize_formats(&mut self.formats, self.body.chars().count());
    }

    pub fn toggle_format(&mut self, range: Range<usize>, attr: FormatAttr) {
        let n = self.body.chars().count();
        toggle_run_format(&mut self.formats, n, range, attr);
    }

    #[cfg(test)]
    pub fn format_at(&self, index: usize) -> RunFormat {
        run_format_at(&self.formats, index)
    }

    #[cfg(test)]
    pub fn format_segments(&self) -> Vec<(Range<usize>, RunFormat)> {
        run_segments(&self.formats, self.body.chars().count())
    }
}

pub(crate) fn run_format_at(runs: &[FormatRun], index: usize) -> RunFormat {
    runs.iter()
        .find(|run| run.start <= index && index < run.end)
        .map(|run| run.format)
        .unwrap_or_default()
}

pub(crate) fn run_segments(runs: &[FormatRun], len: usize) -> Vec<(Range<usize>, RunFormat)> {
    let mut segments = Vec::new();
    let mut index = 0;
    while index < len {
        let format = run_format_at(runs, index);
        let mut end = index + 1;
        while end < len && run_format_at(runs, end) == format {
            end += 1;
        }
        segments.push((index..end, format));
        index = end;
    }
    segments
}

pub(crate) fn runs_have_format(
    runs: &[FormatRun],
    len: usize,
    range: &Range<usize>,
    attr: FormatAttr,
) -> bool {
    let start = range.start.min(len);
    let end = range.end.min(len);
    (start..end).all(|index| match attr {
        FormatAttr::Bold => run_format_at(runs, index).bold,
        FormatAttr::Italic => run_format_at(runs, index).italic,
        FormatAttr::Underline => run_format_at(runs, index).underline,
    })
}

pub(crate) fn toggle_run_format(
    runs: &mut Vec<FormatRun>,
    len: usize,
    range: Range<usize>,
    attr: FormatAttr,
) {
    let mut per: Vec<RunFormat> = (0..len).map(|index| run_format_at(runs, index)).collect();
    let start = range.start.min(len);
    let end = range.end.min(len);
    let all = (start..end).all(|index| match attr {
        FormatAttr::Bold => per[index].bold,
        FormatAttr::Italic => per[index].italic,
        FormatAttr::Underline => per[index].underline,
    });
    let value = !all;
    for format in per.iter_mut().take(end).skip(start) {
        match attr {
            FormatAttr::Bold => format.bold = value,
            FormatAttr::Italic => format.italic = value,
            FormatAttr::Underline => format.underline = value,
        }
    }
    let mut rebuilt = Vec::new();
    let mut index = 0;
    while index < len {
        let format = per[index];
        let mut end = index + 1;
        while end < len && per[end] == format {
            end += 1;
        }
        if format != RunFormat::default() {
            rebuilt.push(FormatRun {
                start: index,
                end,
                format,
            });
        }
        index = end;
    }
    *runs = rebuilt;
    normalize_formats(runs, len);
}

pub(crate) fn adjust_formats(runs: &mut Vec<FormatRun>, old: &str, new: &str) {
    adjust_formats_with(runs, old, new, None);
}

/// Like `adjust_formats`, but text inserted by the edit gets `forced` instead
/// of the formatting at the insertion point. The editor uses this for the
/// pending B/I/U state: toggling a style with only a cursor active styles the
/// next typed text.
pub(crate) fn adjust_formats_with(
    runs: &mut Vec<FormatRun>,
    old: &str,
    new: &str,
    forced: Option<RunFormat>,
) {
    if runs.is_empty() && forced.is_none_or(|format| format == RunFormat::default()) {
        return;
    }
    let old_chars: Vec<char> = old.chars().collect();
    let new_chars: Vec<char> = new.chars().collect();
    let old_len = old_chars.len();
    let new_len = new_chars.len();

    let mut prefix = 0;
    while prefix < old_len && prefix < new_len && old_chars[prefix] == new_chars[prefix] {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < old_len.saturating_sub(prefix)
        && suffix < new_len.saturating_sub(prefix)
        && old_chars[old_len - 1 - suffix] == new_chars[new_len - 1 - suffix]
    {
        suffix += 1;
    }

    let new_start = prefix;
    let new_end = new_len - suffix;

    let insert_format = forced.unwrap_or_else(|| {
        if new_start < new_end {
            // insertion point = prefix (char index in old)
            runs.iter()
                .find(|r| r.start <= prefix && prefix < r.end)
                .map(|r| r.format)
                .unwrap_or_default()
        } else {
            RunFormat::default()
        }
    });

    fn format_at_old(runs: &[FormatRun], idx: usize) -> RunFormat {
        runs.iter()
            .find(|r| r.start <= idx && idx < r.end)
            .map(|r| r.format)
            .unwrap_or_default()
    }

    let mut per = vec![RunFormat::default(); new_len];
    for (j, format) in per.iter_mut().enumerate() {
        if j < prefix {
            *format = format_at_old(runs, j);
        } else if j >= new_end {
            let old_idx = old_len - (new_len - j);
            if old_idx < old_len {
                *format = format_at_old(runs, old_idx);
            }
        } else {
            *format = insert_format;
        }
    }

    let mut new_runs = Vec::new();
    let mut i = 0;
    while i < new_len {
        let f = per[i];
        let mut j = i + 1;
        while j < new_len && per[j] == f {
            j += 1;
        }
        if f != RunFormat::default() {
            new_runs.push(FormatRun {
                start: i,
                end: j,
                format: f,
            });
        }
        i = j;
    }
    *runs = new_runs;
    normalize_formats(runs, new_len);
}

fn normalize_formats(runs: &mut Vec<FormatRun>, len: usize) {
    for r in runs.iter_mut() {
        if r.start > len {
            r.start = len;
        }
        if r.end > len {
            r.end = len;
        }
        if r.start > r.end {
            r.end = r.start;
        }
    }
    runs.retain(|r| r.start < r.end);
    runs.sort_by_key(|r| r.start);
    let mut merged: Vec<FormatRun> = Vec::new();
    for r in runs.drain(..) {
        if let Some(last) = merged.last_mut() {
            if last.end == r.start && last.format == r.format {
                last.end = r.end;
                continue;
            }
        }
        merged.push(r);
    }
    *runs = merged;
}
/// How much of the condensed conversation stays in the request. At about 300
/// tokens it is a paragraph of memory, not a second story.
pub(crate) const CHAT_MEMORY_CHARS: usize = 1200;

pub(crate) fn one_u32() -> u32 {
    1
}
