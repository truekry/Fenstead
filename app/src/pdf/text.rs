//! Splitting prose into paragraphs and fitting it to the measure.

use super::*;
use std::ops::Range;

/// A title as wide as the row allows; anything longer ends in an ellipsis
/// rather than running into the page number.
pub(crate) fn fit(text: &str, size: f32, max_width: f32) -> String {
    if measure(text, size, Face::Roman) <= max_width {
        return text.to_string();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut test = out.clone();
        test.push(ch);
        if measure(&format!("{test}…"), size, Face::Roman) > max_width {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

/// Split a chapter into paragraphs: blank lines separate them, single line
/// breaks inside a paragraph are treated as wrapping, not as new paragraphs.
#[cfg(test)]
pub(crate) fn paragraphs(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
        } else {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(line);
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    blocks
}

/// Char-index ranges of every non-empty paragraph, excluding surrounding
/// whitespace so the slice can be rendered directly.
pub(crate) fn paragraph_ranges(text: &str) -> Vec<Range<usize>> {
    let chars: Vec<char> = text.chars().collect();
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

/// Char-index ranges of the whitespace-separated words in `text`.
pub(crate) fn word_ranges(text: &str) -> Vec<Range<usize>> {
    let chars: Vec<char> = text.chars().collect();
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        ranges.push(start..i);
    }
    ranges
}

pub(crate) fn wrap(text: &str, size: f32, max_width: f32, face: Face) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if line.is_empty() {
            if measure(word, size, face) > max_width {
                // A single word wider than the line is broken by character.
                let mut chunk = String::new();
                for ch in word.chars() {
                    let mut test = chunk.clone();
                    test.push(ch);
                    if measure(&test, size, face) > max_width && !chunk.is_empty() {
                        lines.push(std::mem::take(&mut chunk));
                    }
                    chunk.push(ch);
                }
                line = chunk;
            } else {
                line.push_str(word);
            }
        } else {
            let width =
                measure(&line, size, face) + measure(" ", size, face) + measure(word, size, face);
            if width <= max_width {
                line.push(' ');
                line.push_str(word);
            } else {
                lines.push(std::mem::take(&mut line));
                line.push_str(word);
            }
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}
