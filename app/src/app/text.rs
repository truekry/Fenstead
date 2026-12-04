//! Pure text helpers: character ranges, paragraph splitting and draft application.

use super::*;

pub(crate) fn slice_chars<'a>(text: &'a str, range: &Range<usize>) -> &'a str {
    let start = byte_index(text, range.start);
    let end = byte_index(text, range.end).min(text.len());
    if start <= end {
        &text[start..end]
    } else {
        ""
    }
}

pub(crate) fn byte_index(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map(|(byte, _)| byte)
        .unwrap_or(text.len())
}

/// One place in the chapter where a lorebook name, alias or trigger appears.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LoreHit {
    pub range: Range<usize>,
    pub key: String,
    pub name: String,
}

/// Every whole-word match of a lorebook name, alias or trigger in `text`.
/// Overlapping matches are reduced to the longest one at the same start, so a
/// phrase like “Mira Vale” is not also underlined as “Mira”.
pub(crate) fn lore_hits(text: &str, lore: &[LoreEntry]) -> Vec<LoreHit> {
    let lower = text.to_lowercase();
    let mut hits = Vec::new();
    for entry in lore {
        let mut terms: Vec<String> = Vec::new();
        let name = entry.name.trim();
        if name.chars().count() > 1 {
            terms.push(name.to_string());
        }
        terms.extend(entry.alias_list().into_iter().map(str::to_string));
        terms.extend(entry.trigger_list().into_iter().map(str::to_string));
        terms.sort_by_key(|term| std::cmp::Reverse(term.chars().count()));
        terms.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        for term in terms {
            let term = term.trim();
            if term.chars().count() < 2 {
                continue;
            }
            let needle = term.to_lowercase();
            if needle.is_empty() {
                continue;
            }
            for (byte_start, _) in lower.match_indices(&needle) {
                let start = lower[..byte_start].chars().count();
                let end = start + needle.chars().count();
                if !lore_word_boundary(text, start, end) {
                    continue;
                }
                hits.push(LoreHit {
                    range: start..end,
                    key: entry.key.clone(),
                    name: entry.name.clone(),
                });
            }
        }
    }
    hits.sort_by(|a, b| {
        a.range
            .start
            .cmp(&b.range.start)
            .then_with(|| b.range.end.cmp(&a.range.end))
    });
    let mut out: Vec<LoreHit> = Vec::new();
    for hit in hits {
        if out
            .last()
            .is_some_and(|last| hit.range.start < last.range.end)
        {
            continue;
        }
        out.push(hit);
    }
    out
}

fn lore_word_boundary(text: &str, start: usize, end: usize) -> bool {
    let start_byte = byte_index(text, start);
    let end_byte = byte_index(text, end);
    let word_char = |ch: char| ch.is_alphanumeric() || ch == '\'' || ch == '’' || ch == '-';
    let before = text[..start_byte].chars().next_back();
    let after = text[end_byte..].chars().next();
    !before.is_some_and(word_char) && !after.is_some_and(word_char)
}

pub(crate) fn replace_char_range(text: &str, range: &Range<usize>, replacement: &str) -> String {
    let start = byte_index(text, range.start);
    let end = byte_index(text, range.end).min(text.len());
    let mut out = String::with_capacity(text.len() + replacement.len());
    out.push_str(&text[..start]);
    out.push_str(replacement);
    out.push_str(&text[end..]);
    out
}

/// Add a paragraph to the chapter without ever leaving more than one blank
/// line between the old text and the new.
pub(crate) fn append_draft(body: &str, text: &str) -> String {
    let text = text.trim();
    if body.trim().is_empty() {
        text.to_string()
    } else {
        format!("{}\n\n{text}", body.trim_end())
    }
}

/// Drop a chapter's brainstorm: every message and the condensed memory that
/// stood in for the oldest ones.
pub(crate) fn clear_chapter_chat(chapter: &mut Chapter) {
    chapter.chat.clear();
    chapter.chat_summary.clear();
}

/// The bin belongs to the newest question or answer only: a system note has
/// nothing to undo, and a running answer is not part of the history yet.
pub(crate) fn removable_last(chapter: &Chapter, busy: bool) -> bool {
    !busy
        && matches!(
            chapter.chat.last().map(|message| message.role.as_str()),
            Some("user" | "assistant")
        )
}

/// Remove exactly one line of the conversation, the newest. Question and answer
/// are never grouped, so the author can step back entry by entry.
pub(crate) fn pop_last_message(chapter: &mut Chapter) -> Option<ChatMessage> {
    chapter.chat.pop()
}

/// Add new facts to a lore entry without losing what was already known.
pub(crate) fn append_lore(existing: &str, facts: &str) -> String {
    let existing = existing.trim();
    let facts = facts.trim();
    if existing.is_empty() {
        facts.to_string()
    } else if facts.is_empty() {
        existing.to_string()
    } else {
        format!("{existing}\n\n{facts}")
    }
}

/// Put a draft into the chapter. Choosing Accept is the only place this
/// happens, and it refuses when the chapter moved since the draft was asked
/// for, rather than replacing text the model never saw.
pub(crate) fn apply_draft(draft: &Draft, body: &str) -> Result<String, String> {
    if draft.base_hash != crate::model::content_hash(body) {
        return Err(
            "The chapter changed since this draft was made. Retry the draft on the current text."
                .to_string(),
        );
    }
    let text = draft.text.trim();
    if text.is_empty() {
        return Err("The draft is empty.".to_string());
    }
    if matches!(draft.action.as_str(), "rewrite" | "elaborate") {
        let (start, end) = draft
            .range
            .ok_or_else(|| "This draft has no passage to replace.".to_string())?;
        if start >= end || end > body.chars().count() {
            return Err("The passage this draft rewrites is no longer in the chapter.".to_string());
        }
        let range = start..end;
        if let Some(source) = &draft.source {
            if slice_chars(body, &range) != source {
                return Err(
                    "The passage changed since this draft was made. Retry the draft.".to_string(),
                );
            }
        }
        Ok(replace_char_range(body, &range, text))
    } else {
        Ok(append_draft(body, text))
    }
}

/// Accepting is the only way a draft reaches the chapter, and only then does
/// the note that produced it retire. A deleted or failed draft leaves it for
/// the next try.
pub(crate) fn accept_into(chapter: &mut Chapter, draft: &Draft) -> Result<(), String> {
    let body = apply_draft(draft, &chapter.body)?;
    chapter.set_body(body);
    // Only a continuation uses up the steering note. A rewrite or an
    // elaboration leaves the author's note for the next stretch of prose.
    if draft.action == "continue" {
        chapter.steering.clear();
    }
    Ok(())
}

/// The paragraph before and after a passage, for a rewrite or an elaboration.
/// Both are shortened: the model should see the join, not a second page.
pub(crate) fn neighbour_paragraphs(
    body: &str,
    range: &Range<usize>,
) -> (Option<String>, Option<String>) {
    let paragraphs = paragraph_ranges(body);
    let before = paragraphs
        .iter()
        .take_while(|paragraph| paragraph.end <= range.start)
        .last()
        .map(|paragraph| slice_chars(body, paragraph));
    let after = paragraphs
        .iter()
        .find(|paragraph| paragraph.start >= range.end)
        .map(|paragraph| slice_chars(body, paragraph));
    (
        before.map(|text| crate::ai::trim_chars(text.trim(), 600)),
        after.map(|text| crate::ai::trim_chars(text.trim(), 600)),
    )
}

/// True when a draft hands back a long piece of the read-only context around
/// the passage. The author is told; nothing is blocked or retried.
pub(crate) fn draft_repeats_neighbour(
    draft: &str,
    before: Option<&str>,
    after: Option<&str>,
) -> bool {
    let draft = draft.trim();
    if draft.is_empty() {
        return false;
    }
    [before, after].into_iter().flatten().any(|neighbour| {
        let neighbour = neighbour.trim();
        if neighbour.chars().count() < 40 {
            return false;
        }
        let head: String = neighbour.chars().take(40).collect();
        draft.contains(&head)
    })
}

pub(crate) fn last_paragraph_range(body: &str) -> Option<Range<usize>> {
    let trimmed = body.trim_end();
    if trimmed.is_empty() {
        return None;
    }
    let start_byte = trimmed.rfind("\n\n").map(|i| i + 2).unwrap_or(0);
    let start = trimmed[..start_byte].chars().count();
    let end = trimmed.chars().count();
    if start >= end {
        None
    } else {
        Some(start..end)
    }
}

/// Char ranges of every non-empty paragraph. A blank line separates
/// paragraphs; the ranges exclude surrounding whitespace, so corrections can
/// be spliced back without touching the page's spacing.
pub(crate) fn paragraph_ranges(body: &str) -> Vec<Range<usize>> {
    let chars: Vec<char> = body.chars().collect();
    let mut ranges = Vec::new();
    let mut start: Option<usize> = None;
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '\n' {
            let mut next = index + 1;
            while next < chars.len()
                && (chars[next] == ' ' || chars[next] == '\t' || chars[next] == '\r')
            {
                next += 1;
            }
            if next < chars.len() && chars[next] == '\n' {
                if let Some(begin) = start.take() {
                    let mut end = index;
                    while end > begin && chars[end - 1].is_whitespace() {
                        end -= 1;
                    }
                    if end > begin {
                        ranges.push(begin..end);
                    }
                }
                index = next + 1;
                continue;
            }
        }
        if !chars[index].is_whitespace() && start.is_none() {
            start = Some(index);
        }
        index += 1;
    }
    if let Some(begin) = start {
        let mut end = chars.len();
        while end > begin && chars[end - 1].is_whitespace() {
            end -= 1;
        }
        if end > begin {
            ranges.push(begin..end);
        }
    }
    ranges
}

/// How much of a rewrite is just the passage again. Words are compared in
/// order, ignoring case and punctuation, so "The sea was very beautiful." and
/// "the sea was very beautiful" count as the same text. A true rewrite shares
/// names and a few nouns, not most of its positions.
pub(crate) fn echo_similarity(answer: &str, source: &str) -> f32 {
    fn words(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut word = String::new();
        for ch in text.chars() {
            if ch.is_alphanumeric() {
                word.extend(ch.to_lowercase());
            } else if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
        }
        if !word.is_empty() {
            out.push(word);
        }
        out
    }
    let answer = words(answer);
    let source = words(source);
    let longest = answer.len().max(source.len());
    if longest == 0 {
        return 0.0;
    }
    if answer == source {
        return 1.0;
    }
    let same = answer
        .iter()
        .zip(source.iter())
        .filter(|(a, b)| a == b)
        .count();
    same as f32 / longest as f32
}

/// Splice paragraph corrections into a body. Ranges are char indices into the
/// same text the correction was made from; they are applied bottom-up so each
/// one keeps addressing the words it was measured against. Out-of-range values
/// are clamped instead of panicking: a half-written chapter must never take the
/// window down.
pub(crate) fn apply_corrections(body: &str, corrections: &[(Range<usize>, String)]) -> String {
    let mut chars: Vec<char> = body.chars().collect();
    for (range, text) in corrections.iter().rev() {
        let start = range.start.min(chars.len());
        let end = range.end.clamp(start, chars.len());
        chars.splice(start..end, text.chars());
    }
    chars.into_iter().collect()
}

/// What the status line says about the open chapter: words, characters and
/// paragraphs, counted from the text the author sees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TextStats {
    pub words: usize,
    pub chars: usize,
    pub chars_no_spaces: usize,
    pub paragraphs: usize,
}

pub(crate) fn text_stats(text: &str) -> TextStats {
    TextStats {
        words: text.split_whitespace().count(),
        chars: text.chars().count(),
        chars_no_spaces: text.chars().filter(|ch| !ch.is_whitespace()).count(),
        paragraphs: paragraph_ranges(text).len(),
    }
}

/// A blank field sends nothing.
pub(crate) fn brainstorm_send_text(input: &str) -> Option<String> {
    let text = input.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

fn list_edits(body: &str, selection: &Range<usize>, numbered: bool) -> Vec<(Range<usize>, String)> {
    let paragraphs = paragraph_ranges(body);
    let chars: Vec<char> = body.chars().collect();

    // Affected paragraphs.
    let affected: Vec<Range<usize>> = if selection.start == selection.end {
        // empty selection -> paragraph containing cursor
        paragraphs
            .into_iter()
            .filter(|p| p.start <= selection.start && selection.start <= p.end)
            .collect()
    } else {
        paragraphs
            .into_iter()
            .filter(|p| p.start < selection.end && p.end > selection.start)
            .collect()
    };

    if affected.is_empty() {
        return Vec::new();
    }

    // Strip any bullet/number prefix from a paragraph's text.
    fn strip_prefix(text: &str) -> &str {
        if let Some(rest) = text.strip_prefix("• ") {
            return rest;
        }
        let c: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < c.len() && c[i].is_ascii_digit() {
            i += 1;
        }
        if i > 0 && i + 1 < c.len() && c[i] == '.' && c[i + 1] == ' ' {
            let byte = text
                .char_indices()
                .nth(i + 2)
                .map(|(b, _)| b)
                .unwrap_or(text.len());
            return &text[byte..];
        }
        text
    }

    fn is_numbered(text: &str) -> bool {
        let c: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < c.len() && c[i].is_ascii_digit() {
            i += 1;
        }
        i > 0 && i + 1 < c.len() && c[i] == '.' && c[i + 1] == ' '
    }

    // Determine whether every affected paragraph already has the requested style.
    let all_requested = affected.iter().all(|r| {
        let text: String = chars[r.start..r.end].iter().collect();
        if numbered {
            is_numbered(&text)
        } else {
            text.starts_with("• ")
        }
    });

    let stripped: Vec<String> = affected
        .iter()
        .map(|r| {
            let text: String = chars[r.start..r.end].iter().collect();
            strip_prefix(&text).to_string()
        })
        .collect();

    let mut transformed: Vec<String> = Vec::new();
    if all_requested {
        for t in stripped {
            transformed.push(t);
        }
    } else if numbered {
        for (i, t) in stripped.iter().enumerate() {
            transformed.push(format!("{}. {}", i + 1, t));
        }
    } else {
        for t in stripped {
            transformed.push(format!("• {}", t));
        }
    }

    affected.into_iter().zip(transformed).collect()
}

pub(crate) fn toggle_list_prefixes(
    body: &str,
    selection: &Range<usize>,
    numbered: bool,
) -> (String, Range<usize>) {
    let edits = list_edits(body, selection, numbered);
    if edits.is_empty() {
        return (body.to_string(), selection.clone());
    }
    let chars: Vec<char> = body.chars().collect();
    let mut result: Vec<char> = Vec::new();
    let mut cursor = 0usize;
    let mut range_start = 0usize;
    let mut range_end = 0usize;
    for (idx, (range, new_text)) in edits.iter().enumerate() {
        if idx == 0 {
            result.extend_from_slice(&chars[0..range.start]);
            range_start = result.len();
        } else {
            result.extend_from_slice(&chars[cursor..range.start]);
        }
        result.extend(new_text.chars());
        range_end = result.len();
        cursor = range.end;
    }
    result.extend_from_slice(&chars[cursor..]);
    (result.into_iter().collect(), range_start..range_end)
}

pub(crate) fn toggle_list_prefixes_with_formats(
    body: &str,
    formats: &mut Vec<crate::model::FormatRun>,
    selection: &Range<usize>,
    numbered: bool,
) -> (String, Range<usize>) {
    let edits = list_edits(body, selection, numbered);
    if edits.is_empty() {
        return (body.to_string(), selection.clone());
    }
    let mut current = body.to_string();
    for (range, new_text) in edits.iter().rev() {
        let before = current.clone();
        let after = replace_char_range(&current, range, new_text);
        crate::model::adjust_formats(formats, &before, &after);
        current = after;
    }
    let (_, range) = toggle_list_prefixes(body, selection, numbered);
    (current, range)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_count_words_characters_and_paragraphs() {
        let stats = text_stats("Mira walked.\n\nThe bell rang once.");
        assert_eq!(stats.words, 6);
        assert_eq!(stats.paragraphs, 2);
        assert_eq!(stats.chars, 33);
        assert_eq!(stats.chars_no_spaces, 27);

        let unicode = text_stats("Grüße — 世界");
        assert_eq!(unicode.words, 3);
        assert_eq!(unicode.chars, 10);
        assert_eq!(unicode.chars_no_spaces, 8);
    }

    #[test]
    fn empty_text_has_no_words_or_paragraphs() {
        let stats = text_stats("  \n\n ");
        assert_eq!(stats.words, 0);
        assert_eq!(stats.paragraphs, 0);
        assert_eq!(stats.chars, 5);
        assert_eq!(stats.chars_no_spaces, 0);
    }

    #[test]
    fn bullet_toggle_on_and_off() {
        let body = "First paragraph.\n\nSecond paragraph.";
        let (on, _) = toggle_list_prefixes(body, &(0..body.chars().count()), false);
        assert_eq!(on, "• First paragraph.\n\n• Second paragraph.");
        let (off, _) = toggle_list_prefixes(&on, &(0..on.chars().count()), false);
        assert_eq!(off, body);
    }

    #[test]
    fn numbered_toggle_on_and_off() {
        let body = "First paragraph.\n\nSecond paragraph.";
        let (on, _) = toggle_list_prefixes(body, &(0..body.chars().count()), true);
        assert_eq!(on, "1. First paragraph.\n\n2. Second paragraph.");
        let (off, _) = toggle_list_prefixes(&on, &(0..on.chars().count()), true);
        assert_eq!(off, body);
    }

    #[test]
    fn mixed_selection_unifies_prefixes() {
        let body = "• Bullet.\n\nPlain paragraph.";
        let (out, _) = toggle_list_prefixes(body, &(0..body.chars().count()), false);
        assert_eq!(out, "• Bullet.\n\n• Plain paragraph.");
    }

    #[test]
    fn selection_inside_one_paragraph() {
        let body = "First paragraph.\n\nSecond paragraph.";
        let (out, range) = toggle_list_prefixes(body, &(0..5), false);
        assert_eq!(out, "• First paragraph.\n\nSecond paragraph.");
        assert_eq!(range, 0.."• First paragraph.".chars().count());
    }

    #[test]
    fn bulleted_list_keeps_bold_inside_the_paragraph() {
        let body = "Hello world";
        let mut formats = vec![crate::model::FormatRun {
            start: 6,
            end: 11,
            format: crate::model::RunFormat {
                bold: true,
                ..Default::default()
            },
        }];
        let (new_body, _) = toggle_list_prefixes_with_formats(
            body,
            &mut formats,
            &(0..body.chars().count()),
            false,
        );
        assert_eq!(new_body, "• Hello world");
        assert!(formats
            .iter()
            .any(|r| r.start == 8 && r.end == 13 && r.format.bold));
    }

    #[test]
    fn numbered_list_keeps_formatting_across_two_paragraphs() {
        let body = "First.\n\nSecond bold.";
        let mut formats = vec![crate::model::FormatRun {
            start: 15,
            end: 19,
            format: crate::model::RunFormat {
                bold: true,
                ..Default::default()
            },
        }];
        let (new_body, _) =
            toggle_list_prefixes_with_formats(body, &mut formats, &(0..body.chars().count()), true);
        assert_eq!(new_body, "1. First.\n\n2. Second bold.");
        assert!(formats
            .iter()
            .any(|r| r.start == 21 && r.end == 25 && r.format.bold));
    }

    #[test]
    fn lore_hits_find_names_aliases_and_triggers_without_partial_words() {
        let lore = vec![
            LoreEntry {
                key: "X-L001".to_string(),
                name: "Mira Vale".to_string(),
                category: "Character".to_string(),
                aliases: "the cartographer".to_string(),
                triggers: "Brinehouse, salt key".to_string(),
                description: String::new(),
                pinned: false,
                invented: false,
            },
            LoreEntry {
                key: "X-L002".to_string(),
                name: "Mira".to_string(),
                category: "Character".to_string(),
                aliases: String::new(),
                triggers: String::new(),
                description: String::new(),
                pinned: false,
                invented: false,
            },
        ];
        let body = "Mira Vale crossed Brinehouse with the salt key. Miras stayed home.";
        let hits = lore_hits(body, &lore);
        let words: Vec<&str> = hits
            .iter()
            .map(|hit| slice_chars(body, &hit.range))
            .collect();
        assert_eq!(words, vec!["Mira Vale", "Brinehouse", "salt key"]);
    }
}
