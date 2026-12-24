//! Find and replace across the open chapter or the whole book.

use super::*;

impl FolioApp {
    pub(crate) fn open_find(&mut self) {
        if self.library.stories.is_empty() {
            self.notify(
                "Start a story first — then its chapters can be searched.",
                false,
            );
            return;
        }
        self.page = Page::Write;
        self.open_tab(Tab::Find);
        self.find_focus = true;
        self.find_replace = false;
        self.find_index = None;
    }

    pub(crate) fn open_find_replace(&mut self) {
        if self.library.stories.is_empty() {
            self.open_find();
            return;
        }
        self.open_find();
        self.find_replace = true;
        self.find_focus = true;
    }

    /// Walk to the next or previous match in the open chapter. `F3` and
    /// `Shift+F3` use this; the Find view opens so the count is visible.
    pub(crate) fn step_find(&mut self, forward: bool) {
        let query = self.find_query.trim().to_string();
        if query.is_empty() {
            self.open_find();
            return;
        }
        let Some(story) = self.library.stories.get(self.active_story) else {
            return;
        };
        let Some(chapter) = story.chapters.get(self.active_chapter) else {
            return;
        };
        let ranges = find_char_ranges_opts(
            &chapter.body,
            &query,
            self.find_match_case,
            self.find_whole_word,
        );
        let chapter_id = chapter.key.clone();
        if ranges.is_empty() {
            self.find_index = None;
            self.open_tab(Tab::Find);
            self.notify(format!("No match for “{query}”."), false);
            return;
        }
        let index =
            step_find_hit(self.find_index, ranges.len(), forward).expect("ranges are not empty");
        self.find_index = Some(index);
        self.pending_selection = Some((chapter_id, ranges[index].clone()));
        self.open_tab(Tab::Find);
    }

    /// Replace exactly one match and return the range the editor should mark:
    /// the next match, or the replaced text when none is left.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn replace_one_in_chapter(
        &mut self,
        story_id: &str,
        chapter_id: &str,
        query: &str,
        replacement: &str,
        match_case: bool,
        whole_word: bool,
        index: usize,
    ) -> Option<Range<usize>> {
        let (title, old_body, range) = {
            let chapter = self.library.story(story_id)?.chapter(chapter_id)?;
            let ranges = find_char_ranges_opts(&chapter.body, query, match_case, whole_word);
            if ranges.is_empty() {
                return None;
            }
            let range = ranges[index.min(ranges.len() - 1)].clone();
            (chapter.title.clone(), chapter.body.clone(), range)
        };
        let new_body = replace_char_range(&old_body, &range, replacement);
        let new_end = range.start + replacement.chars().count();
        let next = {
            let ranges = find_char_ranges_opts(&new_body, query, match_case, whole_word);
            next_range_after(&ranges, new_end).map(|index| (index, ranges[index].clone()))
        };
        self.library
            .story_mut(story_id)?
            .chapter_mut(chapter_id)?
            .set_body(new_body.clone());
        self.editor_selection = None;
        self.find_index = next.as_ref().map(|(index, _)| *index);
        self.pending_selection = Some((
            chapter_id.to_string(),
            next.as_ref()
                .map(|(_, range)| range.clone())
                .unwrap_or(range.start..new_end),
        ));
        self.mark_dirty();
        self.notify_replaced(
            format!("Replaced one match in “{title}”. Chapter summaries now ask for a refresh."),
            ReplaceUndo {
                story_id: story_id.to_string(),
                chapters: vec![ReplaceChange {
                    chapter_id: chapter_id.to_string(),
                    before: old_body,
                    after: new_body,
                }],
            },
        );
        Some(next.map(|(_, range)| range).unwrap_or(range.start..new_end))
    }

    /// Replace every match in the open chapter (or the whole book when
    /// `only_chapter` is None), keeping the old text so the change can be taken
    /// back from the notice.
    pub(crate) fn replace_in_book(
        &mut self,
        query: &str,
        replacement: &str,
        match_case: bool,
        whole_word: bool,
        only_chapter: Option<String>,
    ) {
        if query.is_empty() {
            return;
        }
        let story_id = self.story_id();
        let mut total = 0usize;
        if let Some(story) = self.library.story(&story_id) {
            for chapter in &story.chapters {
                if only_chapter.as_ref().is_some_and(|id| chapter.key != *id) {
                    continue;
                }
                total += find_char_ranges_opts(&chapter.body, query, match_case, whole_word).len();
            }
        }
        if total == 0 {
            self.notify("There are no matches left to replace.", false);
            return;
        }
        crate::crash::note(format!(
            "replace {total} matches in {}",
            if only_chapter.is_some() {
                "one chapter"
            } else {
                "the book"
            }
        ));
        let mut saved: Vec<ReplaceChange> = Vec::new();
        let mut touched = 0usize;
        if let Some(story) = self.library.story_mut(&story_id) {
            for chapter in &mut story.chapters {
                if only_chapter.as_ref().is_some_and(|id| chapter.key != *id) {
                    continue;
                }
                let (new_body, count) = replace_all_in_text_opts(
                    &chapter.body,
                    query,
                    replacement,
                    match_case,
                    whole_word,
                );
                if count > 0 {
                    let before = chapter.body.clone();
                    chapter.set_body(new_body.clone());
                    saved.push(ReplaceChange {
                        chapter_id: chapter.key.clone(),
                        before,
                        after: new_body,
                    });
                    touched += 1;
                }
            }
        }
        self.editor_selection = None;
        self.pending_selection = None;
        self.mark_dirty();
        self.notify_replaced(
            format!(
                "Replaced {} in {}. Chapter summaries now ask for a refresh.",
                plural(total, "match", "matches"),
                plural(touched, "chapter", "chapters")
            ),
            ReplaceUndo {
                story_id,
                chapters: saved,
            },
        );
    }

    pub(crate) fn restore_replacement(&mut self, undo: ReplaceUndo) {
        crate::crash::note("undo replacement");
        let Some(story) = self.library.story_mut(&undo.story_id) else {
            self.notify("That story is no longer open, so the change stayed.", true);
            return;
        };
        let (restored, skipped) = restore_replace_undo(story, &undo);
        if restored == 0 {
            self.notify(
                "Nothing was put back — the chapter changed after the replacement.",
                skipped > 0,
            );
            return;
        }
        self.editor_selection = None;
        self.pending_selection = None;
        self.mark_dirty();
        let note = if skipped == 0 {
            format!(
                "Replacement undone — {} put back.",
                plural(restored, "chapter", "chapters")
            )
        } else {
            format!(
                "Replacement undone — {} put back; {} changed since and left alone.",
                plural(restored, "chapter", "chapters"),
                plural(skipped, "chapter", "chapters")
            )
        };
        self.notify(note, false);
    }
}

/// Put the old bodies back only where the chapter still holds the replaced text,
/// so an undo never swallows edits made after the replacement.
pub(crate) fn restore_replace_undo(story: &mut Story, undo: &ReplaceUndo) -> (usize, usize) {
    let mut restored = 0usize;
    let mut skipped = 0usize;
    for change in &undo.chapters {
        match story.chapter_mut(&change.chapter_id) {
            Some(chapter) if chapter.body == change.after => {
                chapter.set_body(change.before.clone());
                restored += 1;
            }
            _ => skipped += 1,
        }
    }
    (restored, skipped)
}

/// Character ranges (not bytes) of every non-overlapping match, so a result can
/// be selected in the editor and replaced without breaking on accented text.
pub(crate) fn find_char_ranges(text: &str, query: &str, match_case: bool) -> Vec<Range<usize>> {
    find_char_ranges_opts(text, query, match_case, false)
}

pub(crate) fn find_char_ranges_opts(
    text: &str,
    query: &str,
    match_case: bool,
    whole_word: bool,
) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    let mut out = if match_case {
        let mut out = Vec::new();
        for (byte, matched) in text.match_indices(query) {
            let start = text[..byte].chars().count();
            let end = start + matched.chars().count();
            out.push(start..end);
        }
        out
    } else {
        let (lower, map) = lowercase_with_map(text);
        ranges_in_lower(&lower, &map, &query.to_lowercase())
    };
    if whole_word {
        let chars: Vec<char> = text.chars().collect();
        out.retain(|range| whole_word_match(&chars, range));
    }
    out
}

fn whole_word_match(chars: &[char], range: &Range<usize>) -> bool {
    let before = range
        .start
        .checked_sub(1)
        .and_then(|index| chars.get(index));
    let after = chars.get(range.end);
    let boundary = |character: Option<&char>| character.is_none_or(|ch| !is_word_char(*ch));
    boundary(before) && boundary(after)
}

fn is_word_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_' || character == '\'' || character == '’'
}

/// The UI calls Find every frame. Reuse the lowercased chapter and its map
/// while the text and the query stay the same; an edit changes the key.
pub(crate) fn find_ranges_cached(
    cache: &mut Option<FindCache>,
    text: &str,
    query: &str,
    match_case: bool,
    whole_word: bool,
) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    if match_case || whole_word {
        return find_char_ranges_opts(text, query, match_case, whole_word);
    }
    let stale = cache
        .as_ref()
        .is_some_and(|hit| hit.text != text || hit.query != query);
    if stale || cache.is_none() {
        let (lower, map) = lowercase_with_map(text);
        *cache = Some(FindCache {
            text: text.to_string(),
            query: query.to_string(),
            needle: query.to_lowercase(),
            lower,
            map,
        });
    }
    let hit = cache.as_ref().expect("set above");
    ranges_in_lower(&hit.lower, &hit.map, &hit.needle)
}

/// Ranges from lowercased text and the map of each of its bytes back to the
/// character it came from. Shared by the one-shot and the cached path.
fn ranges_in_lower(lower: &str, map: &[usize], needle: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    for (byte, matched) in lower.match_indices(needle) {
        let Some(start) = map.get(byte).copied() else {
            continue;
        };
        let end = map
            .get(byte + matched.len().saturating_sub(1))
            .copied()
            .unwrap_or(start)
            + 1;
        out.push(start..end);
    }
    out
}

/// Lowercase the text while remembering which original character each byte of
/// the lowercase text came from.
pub(crate) fn lowercase_with_map(text: &str) -> (String, Vec<usize>) {
    let mut lower = String::with_capacity(text.len());
    let mut map = Vec::with_capacity(text.len());
    for (index, character) in text.chars().enumerate() {
        let folded: String = character.to_lowercase().collect();
        for _ in folded.bytes() {
            map.push(index);
        }
        lower.push_str(&folded);
    }
    (lower, map)
}

#[cfg(test)]
pub(crate) fn replace_all_in_text(
    text: &str,
    query: &str,
    replacement: &str,
    match_case: bool,
) -> (String, usize) {
    replace_all_in_text_opts(text, query, replacement, match_case, false)
}

pub(crate) fn replace_all_in_text_opts(
    text: &str,
    query: &str,
    replacement: &str,
    match_case: bool,
    whole_word: bool,
) -> (String, usize) {
    let ranges = find_char_ranges_opts(text, query, match_case, whole_word);
    if ranges.is_empty() {
        return (text.to_string(), 0);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;
    for range in &ranges {
        if range.start > cursor {
            out.extend(chars[cursor..range.start].iter());
        }
        out.push_str(replacement);
        cursor = range.end;
    }
    if cursor < chars.len() {
        out.extend(chars[cursor..].iter());
    }
    (out, ranges.len())
}

/// The first match whose start is at or after `after`, wrapping to the first
/// match when none is left. `None` means there was no match at all.
pub(crate) fn next_range_after(ranges: &[Range<usize>], after: usize) -> Option<usize> {
    if ranges.is_empty() {
        return None;
    }
    ranges
        .iter()
        .position(|range| range.start >= after)
        .or(Some(0))
}

/// The next or previous match, wrapping around. `None` starts at the first
/// (or the last, when going back).
pub(crate) fn step_find_hit(current: Option<usize>, len: usize, forward: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match current {
        Some(index) if index < len => {
            if forward {
                (index + 1) % len
            } else {
                (index + len - 1) % len
            }
        }
        _ => {
            if forward {
                0
            } else {
                len - 1
            }
        }
    })
}
