//! Splitting a chapter into blocks for a block-wise summary.

use super::*;
use std::ops::Range;

/// The default size of one block, in words of the chapter. The author can
/// change it in the settings; tests use this as the fresh-library value.
#[cfg(test)]
pub const SUMMARY_BLOCK_WORDS: usize = crate::model::DEFAULT_SUMMARY_BLOCK_SIZE;

/// The smallest block the settings allow. Below this, a summary would have to
/// ask the model to compress a whole scene into a sentence.
pub const SUMMARY_BLOCK_MIN_WORDS: usize = 1000;

/// The largest block the settings allow.
pub const SUMMARY_BLOCK_MAX_WORDS: usize = 2000;

/// Byte ranges of the chapter's blocks, in reading order. Every word appears
/// exactly once; a block ends at a sentence end, except for extreme unpunctuated spans.
/// When the next sentence would push the block over the target, the block ends
/// at the previous sentence — so it can run slightly past the target only when
/// a single sentence is longer than the target itself.
pub fn summary_blocks(body: &str, target_words: usize) -> Vec<Range<usize>> {
    let target = target_words.clamp(SUMMARY_BLOCK_MIN_WORDS, SUMMARY_BLOCK_MAX_WORDS);
    let mut blocks = Vec::new();
    let mut start: Option<usize> = None;
    let mut end = 0usize;
    let mut words = 0usize;

    for range in sentence_ranges(body) {
        let count = body[range.clone()].split_whitespace().count();
        if count == 0 {
            continue;
        }
        if start.is_some() && (words + count > target || range.end - start.unwrap_or(0) > 24000) {
            blocks.push(start.take().unwrap_or(0)..end);
            words = 0;
        }
        // A missing full stop must not turn a manuscript into one request.
        if count > target * 2 || range.len() > 24000 {
            for word in word_ranges(body, range.clone()) {
                if let Some(begin) = start {
                    if words >= target || word.end - begin > 24000 {
                        blocks.push(begin..end);
                        start = None;
                        words = 0;
                    }
                }
                let mut at = word.start;
                while word.end - at > 24000 {
                    let cut = body.floor_char_boundary(at + 24000);
                    blocks.push(at..cut);
                    at = cut;
                }
                start.get_or_insert(at);
                words += 1;
                end = word.end;
            }
        } else {
            start.get_or_insert(range.start);
            words += count;
        }
        end = range.end;
    }
    if let Some(begin) = start {
        if end > begin {
            blocks.push(begin..end);
        }
    }
    blocks
}

/// The word target of one block summary. In the prompt settings this is the
/// "aim for X words" value of the chapter summary; it applies to every block,
/// not to the merged text. The merged text uses [`summary_range`].
pub fn summary_block_words(settings: &AiSettings) -> u32 {
    PromptKind::Summary.words(&settings.prompts)
}

/// The default length floor of the merged chapter summary. A short chapter
/// still gets a usable memory.
pub const DEFAULT_SUMMARY_MIN_WORDS: u32 = 150;
/// The author cannot set the floor below this.
pub const SUMMARY_MIN_WORDS_FLOOR: u32 = 100;
/// The author cannot set the floor above this.
pub const SUMMARY_MIN_WORDS_CEIL: u32 = 1000;

/// The default ceiling, as a share of the chapter's own words.
pub const DEFAULT_SUMMARY_MAX_PERCENT: u32 = 10;
/// The author cannot set the share below this.
pub const SUMMARY_MAX_PERCENT_FLOOR: u32 = 1;
/// The author cannot set the share above this.
pub const SUMMARY_MAX_PERCENT_CEIL: u32 = 20;

/// The floor of the merged summary, in words.
pub fn summary_min_words(settings: &AiSettings) -> u32 {
    settings
        .prompts
        .summary_min_words
        .unwrap_or(DEFAULT_SUMMARY_MIN_WORDS)
        .clamp(SUMMARY_MIN_WORDS_FLOOR, SUMMARY_MIN_WORDS_CEIL)
}

/// The ceiling of the merged summary, as a percentage of the chapter.
pub fn summary_max_percent(settings: &AiSettings) -> u32 {
    settings
        .prompts
        .summary_max_percent
        .unwrap_or(DEFAULT_SUMMARY_MAX_PERCENT)
        .clamp(SUMMARY_MAX_PERCENT_FLOOR, SUMMARY_MAX_PERCENT_CEIL)
}

/// The whole-chapter summary range, in words: at least the author's minimum,
/// at most the author's share of the chapter. A short chapter may scale below
/// the minimum; the minimum still wins there.
pub fn summary_range(chapter_words: usize, settings: &AiSettings) -> (u32, u32) {
    let min = summary_min_words(settings);
    let percent = summary_max_percent(settings) as u64;
    let scaled = (chapter_words as u64 * percent).div_ceil(100) as u32;
    (min, scaled.max(min))
}

/// The block size the author chose, kept inside what the summariser can use.
pub fn summary_block_size(settings: &AiSettings) -> usize {
    settings
        .summary_block_size
        .clamp(SUMMARY_BLOCK_MIN_WORDS, SUMMARY_BLOCK_MAX_WORDS)
}

/// Trim a summary back to the last finished sentence that still fits the
/// target, with a 20% tolerance. A model that ignores the word limit is not
/// allowed to turn a 90-word memory into a 330-word retelling, but a sentence
/// is never cut in half: when the first sentence alone is longer than the
/// limit it is kept whole. A target of zero means no limit and no change.
///
/// The app no longer uses this for summaries: cutting always drops the end of
/// the passage. It stays as the tested helper the LAN checks exercise.
#[cfg(test)]
pub fn trim_to_target(text: &str, target_words: u32) -> (String, bool) {
    let text = text.trim();
    if target_words == 0 || text.is_empty() {
        return (text.to_string(), false);
    }
    let limit = ((target_words as f64) * 1.2).ceil() as usize;
    if text.split_whitespace().count() <= limit {
        return (text.to_string(), false);
    }
    let mut best: Option<usize> = None;
    for range in sentence_ranges(text) {
        let ends = ends_sentence(text[..range.end].trim_end());
        let words_to_end = text[..range.end].split_whitespace().count();
        if words_to_end <= limit {
            if ends {
                best = Some(range.end);
            }
        } else if best.is_none() {
            // The first sentence already runs past the limit. Keep it whole
            // rather than cutting through a word or a clause.
            best = ends.then_some(range.end);
            break;
        } else {
            break;
        }
    }
    match best {
        Some(end) if end < text.len() => (text[..end].trim_end().to_string(), true),
        _ => (text.to_string(), false),
    }
}

/// Sentence ranges of the chapter, trimmed, in reading order. A sentence ends
/// at `.`, `!` or `?`, even when a closing quote or bracket follows it. A
/// paragraph break without punctuation does not end a sentence.
pub(super) fn sentence_ranges(body: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let mut end = 0usize;
    for range in word_ranges(body, 0..body.len()) {
        if start.is_none() {
            start = Some(range.start);
        }
        end = range.end;
        if ends_sentence_text(&body[range.clone()]) {
            out.push(start.take().unwrap_or(range.start)..end);
        }
    }
    if let Some(begin) = start {
        if end > begin {
            out.push(begin..end);
        }
    }
    out
}

/// True when a word ends a sentence. Closing quotes and brackets after the
/// punctuation still count; a closing quote alone does not.
fn ends_sentence_text(text: &str) -> bool {
    let mut chars = text.trim_end().chars().rev().peekable();
    while let Some(&ch) = chars.peek() {
        if matches!(
            ch,
            '"' | '\'' | '”' | '’' | ')' | ']' | '»' | '«' | '“' | '‘' | '›' | '‹'
        ) {
            chars.next();
        } else {
            break;
        }
    }
    matches!(chars.next(), Some('.' | '!' | '?' | '…'))
}

fn word_ranges(body: &str, range: Range<usize>) -> Vec<Range<usize>> {
    let text = &body[range.clone()];
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (offset, ch) in text.char_indices() {
        if ch.is_whitespace() {
            if let Some(begin) = start.take() {
                out.push(range.start + begin..range.start + offset);
            }
        } else if start.is_none() {
            start = Some(offset);
        }
    }
    if let Some(begin) = start {
        out.push(range.start + begin..range.start + text.len());
    }
    out
}

/// A conservative hint for German prose. Other languages follow the source.
/// Explicit author instructions take precedence over automatic hints.
pub(crate) fn german_prose(text: &str) -> bool {
    let mut german = 0;
    let mut english = 0;
    for word in text
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .take(600)
    {
        match word.to_lowercase().as_str() {
            "der" | "die" | "das" | "den" | "dem" | "des" | "und" | "nicht" | "eine" | "einer"
            | "einen" | "mit" | "auf" | "sie" | "war" | "wurde" | "sich" | "blieb" | "hatte"
            | "im" | "am" | "für" => german += 1,
            "the" | "and" | "was" | "she" | "he" | "they" | "his" | "her" | "with" | "from"
            | "had" | "were" => english += 1,
            _ => {}
        }
    }
    german >= 3 && german > english * 2
}

pub(crate) fn summary_language(text: &str, custom: bool) -> &'static str {
    if custom {
        "Use the passage language unless the author's summary instruction explicitly requests another language."
    } else if german_prose(text) {
        "Schreibe die gesamte Zusammenfassung auf Deutsch. Nenne auch Rufnamen und Spitznamen. Bewahre Verbote, Bedingungen, Fristen, Zahlen und ausdrücklich offene Fragen. Erfinde keine Fragen. Fasse wiederholte Tätigkeiten in einem Satz zusammen, ohne Routen oder Geräusche aufzuzählen."
    } else {
        "Write entirely in the language of the source text. Do not translate it into English."
    }
}

pub(crate) fn has_unresolved(text: &str) -> bool {
    let lower = text.to_lowercase();
    [
        "ungeklärt",
        "unbekannt",
        "unklar",
        "ungewiss",
        "offen,",
        "blieb offen",
        "blieben offen",
        "unbeantwortet",
        "unaufgeklärt",
        "niemand wusste",
        "wusste nicht",
        "unresolved",
        "unknown",
        "remained open",
        "unclear",
        "unanswered",
        "?",
    ]
    .iter()
    .any(|key| lower.contains(key))
}

pub(crate) fn continuity_sentences(text: &str) -> String {
    let mut lines = Vec::new();
    let mut bytes = 0;
    for range in sentence_ranges(text).into_iter().rev() {
        let sentence = &text[range];
        let lower = sentence.to_lowercase();
        if has_unresolved(sentence)
            || [
                "durfte",
                "darf ",
                "erst wenn",
                "nur wenn",
                "verboten",
                "frühestens",
                "spätestens",
                "not until",
                "only after",
                "forbidden",
                "only if",
                "genannt",
                "nannten",
                "nannte",
                "bekannt als",
                "spitzname",
                "rufname",
                "deckname",
                "beiname",
                "alias",
                "nickname",
                "known as",
                "called",
            ]
            .iter()
            .any(|key| lower.contains(key))
        {
            if bytes + sentence.len() > 2400 {
                continue;
            }
            bytes += sentence.len();
            lines.push(sentence);
        }
    }
    lines.reverse();
    lines.join("\n")
}
