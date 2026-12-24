//! Splitting prose into paragraphs and fitting it to the measure.

use super::*;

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

/// One stretch of chapter text in a single combination of styles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RichSpan {
    pub text: String,
    pub format: crate::model::RunFormat,
}

/// A paragraph after reading inline format tags and native runs. Line breaks
/// inside it are soft breaks; blank lines separate paragraphs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RichParagraph {
    pub spans: Vec<RichSpan>,
    pub centered: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FormatTag {
    Bold,
    Italic,
    Underline,
    Center,
}

/// One recognised tag at the start of `text`: its byte length, kind and
/// whether it opens or closes. Anything else, including `[b ]` or `[note]`,
/// is ordinary text.
fn tag_at(text: &str) -> Option<(usize, FormatTag, bool)> {
    const TAGS: [(&str, FormatTag, bool); 8] = [
        ("[center]", FormatTag::Center, true),
        ("[/center]", FormatTag::Center, false),
        ("[b]", FormatTag::Bold, true),
        ("[/b]", FormatTag::Bold, false),
        ("[i]", FormatTag::Italic, true),
        ("[/i]", FormatTag::Italic, false),
        ("[u]", FormatTag::Underline, true),
        ("[/u]", FormatTag::Underline, false),
    ];
    let bytes = text.as_bytes();
    for (literal, kind, opens) in TAGS {
        let tag = literal.as_bytes();
        if bytes.len() >= tag.len() && bytes[..tag.len()].eq_ignore_ascii_case(tag) {
            return Some((tag.len(), kind, opens));
        }
    }
    None
}

/// Remove every recognised format tag, leaving all other characters, spaces
/// and line endings exactly as they are.
pub(crate) fn strip_format_tags(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut byte = 0;
    while byte < body.len() {
        let rest = &body[byte..];
        if let Some((len, _, _)) = tag_at(rest) {
            byte += len;
            continue;
        }
        let ch = rest.chars().next().expect("char boundary");
        out.push(ch);
        byte += ch.len_utf8();
    }
    out
}

struct RawLine<'a> {
    text: &'a str,
    start_byte: usize,
    start_char: usize,
}

/// Split on CR, LF and CRLF without losing the character offset where each
/// line starts in the original text.
fn split_lines(body: &str) -> Vec<RawLine<'_>> {
    let mut lines = Vec::new();
    let mut start_byte = 0;
    let mut start_char = 0;
    let mut char_index = 0;
    let mut byte = 0;
    while byte < body.len() {
        let ch = body[byte..].chars().next().expect("char boundary");
        if ch == '\r' || ch == '\n' {
            lines.push(RawLine {
                text: &body[start_byte..byte],
                start_byte,
                start_char,
            });
            let crlf = ch == '\r' && body.as_bytes().get(byte + 1) == Some(&b'\n');
            let bytes = if crlf { 2 } else { ch.len_utf8() };
            let chars = if crlf { 2 } else { 1 };
            byte += bytes;
            char_index += chars;
            start_byte = byte;
            start_char = char_index;
        } else {
            byte += ch.len_utf8();
            char_index += 1;
        }
    }
    lines.push(RawLine {
        text: &body[start_byte..],
        start_byte,
        start_char,
    });
    lines
}

/// A whole line wrapped in balanced tags keeps its own paragraph, as it did
/// when tags only worked around complete lines. Inline tags elsewhere stay
/// inside the surrounding paragraph.
fn is_whole_line_wrapper(raw: &str) -> bool {
    let line = raw.trim();
    if !line.starts_with('[') {
        return false;
    }
    let mut stack: Vec<FormatTag> = Vec::new();
    let mut closed_at = None;
    let mut byte = 0;
    while byte < line.len() {
        let rest = &line[byte..];
        if let Some((len, kind, opens)) = tag_at(rest) {
            if opens {
                if closed_at.is_some() {
                    return false;
                }
                stack.push(kind);
            } else {
                let Some(top) = stack.last().copied() else {
                    return false;
                };
                if top != kind {
                    return false;
                }
                stack.pop();
                if stack.is_empty() {
                    closed_at = Some(byte + len);
                }
            }
            byte += len;
        } else {
            if stack.is_empty() {
                return false;
            }
            let ch = rest.chars().next().expect("char boundary");
            byte += ch.len_utf8();
        }
    }
    closed_at == Some(line.len())
}

/// Read the chapter into paragraphs of styled spans. Blank lines separate
/// paragraphs, and a whole-line wrapper is its own paragraph. Stray closing
/// tags stay without effect, unclosed opening tags apply to the rest of their
/// paragraph, and styles never leak into the next paragraph. Native runs OR
/// onto the inline styles.
pub(crate) fn rich_paragraphs(
    body: &str,
    native: &[crate::model::FormatRun],
) -> Vec<RichParagraph> {
    let lines = split_lines(body);
    let mut paragraphs = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if lines[index].text.trim().is_empty() {
            index += 1;
            continue;
        }
        let standalone = is_whole_line_wrapper(lines[index].text);
        let first = index;
        index += 1;
        if !standalone {
            while index < lines.len()
                && !lines[index].text.trim().is_empty()
                && !is_whole_line_wrapper(lines[index].text)
            {
                index += 1;
            }
        }
        let group = &lines[first..index];
        let first_line = &group[0];
        let last_line = &group[group.len() - 1];
        let leading = first_line.text.len() - first_line.text.trim_start().len();
        let last_text = last_line.text.trim_end();
        let start_byte = first_line.start_byte + leading;
        let start_char = first_line.start_char + first_line.text[..leading].chars().count();
        let end_byte = last_line.start_byte + last_text.len();
        if start_byte >= end_byte {
            continue;
        }
        let mut paragraph = parse_inline(&body[start_byte..end_byte], start_char, native);
        trim_spans(&mut paragraph.spans);
        if !paragraph.spans.is_empty() {
            paragraphs.push(paragraph);
        }
    }
    paragraphs
}

fn parse_inline(text: &str, base_char: usize, native: &[crate::model::FormatRun]) -> RichParagraph {
    let mut spans: Vec<RichSpan> = Vec::new();
    let mut centered = false;
    let (mut bold, mut italic, mut underline) = (0u32, 0u32, 0u32);
    let mut byte = 0;
    let mut char_index = base_char;
    while byte < text.len() {
        let rest = &text[byte..];
        if let Some((len, kind, opens)) = tag_at(rest) {
            match kind {
                FormatTag::Center => {
                    if opens {
                        centered = true;
                    }
                }
                FormatTag::Bold => {
                    bold = if opens {
                        bold.saturating_add(1)
                    } else {
                        bold.saturating_sub(1)
                    };
                }
                FormatTag::Italic => {
                    italic = if opens {
                        italic.saturating_add(1)
                    } else {
                        italic.saturating_sub(1)
                    };
                }
                FormatTag::Underline => {
                    underline = if opens {
                        underline.saturating_add(1)
                    } else {
                        underline.saturating_sub(1)
                    };
                }
            }
            // Every recognised tag is ASCII, so its byte count is its char count.
            byte += len;
            char_index += len;
            continue;
        }
        let ch = rest.chars().next().expect("char boundary");
        let original_index = char_index;
        let (emitted, bytes, chars) = if ch == '\r' || ch == '\n' {
            let crlf = ch == '\r' && rest.as_bytes().get(1) == Some(&b'\n');
            (
                '\n',
                if crlf { 2 } else { ch.len_utf8() },
                if crlf { 2 } else { 1 },
            )
        } else {
            (ch, ch.len_utf8(), 1)
        };
        let mut format = crate::model::run_format_at(native, original_index);
        format.bold |= bold > 0;
        format.italic |= italic > 0;
        format.underline |= underline > 0;
        push_char(&mut spans, emitted, format);
        byte += bytes;
        char_index += chars;
    }
    RichParagraph { spans, centered }
}

fn push_char(spans: &mut Vec<RichSpan>, ch: char, format: crate::model::RunFormat) {
    if let Some(last) = spans.last_mut() {
        if last.format == format {
            last.text.push(ch);
            return;
        }
    }
    spans.push(RichSpan {
        text: ch.to_string(),
        format,
    });
}

/// Outer spaces and line breaks exposed by tags at the edges of a paragraph
/// are not part of the prose.
fn trim_spans(spans: &mut Vec<RichSpan>) {
    while let Some(first) = spans.first_mut() {
        let trimmed = first.text.trim_start().to_string();
        if trimmed.is_empty() {
            spans.remove(0);
        } else {
            first.text = trimmed;
            break;
        }
    }
    while let Some(last) = spans.last_mut() {
        let trimmed = last.text.trim_end().to_string();
        if trimmed.is_empty() {
            spans.pop();
        } else {
            last.text = trimmed;
            break;
        }
    }
}

pub(crate) fn wrap(text: &str, size: f32, max_width: f32, face: Face) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let word_width = measure(word, size, face);
        if !line.is_empty() {
            if measure(&line, size, face) + measure(" ", size, face) + word_width <= max_width {
                line.push(' ');
            } else {
                lines.push(std::mem::take(&mut line));
            }
        }
        if word_width <= max_width {
            line.push_str(word);
            continue;
        }
        let mut width = 0.0;
        for ch in word.chars() {
            let advance = measure(&ch.to_string(), size, face);
            if width + advance > max_width && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
                width = 0.0;
            }
            line.push(ch);
            width += advance;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod rich_tests {
    use super::*;
    use crate::model::{FormatRun, RunFormat};

    fn italic() -> RunFormat {
        RunFormat {
            italic: true,
            ..Default::default()
        }
    }

    fn bold() -> RunFormat {
        RunFormat {
            bold: true,
            ..Default::default()
        }
    }

    fn span(text: &str, format: RunFormat) -> RichSpan {
        RichSpan {
            text: text.to_string(),
            format,
        }
    }

    fn flat(paragraph: &RichParagraph) -> String {
        paragraph.spans.iter().map(|s| s.text.as_str()).collect()
    }

    fn run_for(body: &str, needle: &str, format: RunFormat) -> FormatRun {
        let byte = body.find(needle).expect("needle in body");
        let start = body[..byte].chars().count();
        FormatRun {
            start,
            end: start + needle.chars().count(),
            format,
        }
    }

    #[test]
    fn inline_italics_leave_punctuation_and_plain_words_alone() {
        let body = "[i]dinokm[/i], [i]drem[/i] and [i]lok[/i]";
        let paragraphs = rich_paragraphs(body, &[]);
        assert_eq!(paragraphs.len(), 1);
        let paragraph = &paragraphs[0];
        assert!(!paragraph.centered);
        assert_eq!(
            paragraph.spans,
            vec![
                span("dinokm", italic()),
                span(", ", RunFormat::default()),
                span("drem", italic()),
                span(" and ", RunFormat::default()),
                span("lok", italic()),
            ]
        );
        assert_eq!(strip_format_tags(body), "dinokm, drem and lok");
    }

    #[test]
    fn whole_line_wrappers_stay_separate_paragraphs() {
        let body = "Küste\r\n[center][b]My little Pony[/b][/center]\r\n[center][i]Inquisition[/i][/center]\r\nDanach";
        let paragraphs = rich_paragraphs(body, &[]);
        assert_eq!(paragraphs.len(), 4);
        assert_eq!(flat(&paragraphs[0]), "Küste");
        assert!(!paragraphs[0].centered);
        assert_eq!(paragraphs[1].spans, vec![span("My little Pony", bold())]);
        assert!(paragraphs[1].centered);
        assert_eq!(paragraphs[2].spans, vec![span("Inquisition", italic())]);
        assert!(paragraphs[2].centered);
        assert_eq!(flat(&paragraphs[3]), "Danach");
        assert!(!paragraphs[3].centered);
    }

    #[test]
    fn uppercase_nested_tags_and_unicode_offsets_keep_every_style() {
        let body = "Vor\r\n[CENTER][B][i][u]Öl & Maß[/u][/I][/b][/CENTER]\r\nNach";
        let paragraphs = rich_paragraphs(body, &[]);
        assert_eq!(paragraphs.len(), 3);
        let styled = &paragraphs[1];
        assert!(styled.centered);
        assert_eq!(flat(styled), "Öl & Maß");
        assert_eq!(
            styled.spans,
            vec![span(
                "Öl & Maß",
                RunFormat {
                    bold: true,
                    italic: true,
                    underline: true,
                }
            )]
        );
        assert_eq!(flat(&paragraphs[2]), "Nach");
    }

    #[test]
    fn inline_tags_merge_with_native_runs_on_unicode_offsets() {
        let body = "Grüße 🦉 [i]Öl[/i] & Maß\nzweite [b]Zeile[/b]";
        let native = vec![
            run_for(body, "Öl", bold()),
            run_for(
                body,
                "Maß",
                RunFormat {
                    underline: true,
                    ..Default::default()
                },
            ),
        ];
        let paragraphs = rich_paragraphs(body, &native);
        assert_eq!(paragraphs.len(), 1);
        let paragraph = &paragraphs[0];
        assert_eq!(flat(paragraph), "Grüße 🦉 Öl & Maß\nzweite Zeile");
        let format_of = |needle: &str| {
            paragraph
                .spans
                .iter()
                .find(|s| s.text.contains(needle))
                .unwrap_or_else(|| panic!("no span with {needle}"))
                .format
        };
        assert_eq!(format_of("Grüße"), RunFormat::default());
        assert_eq!(
            format_of("Öl"),
            RunFormat {
                bold: true,
                italic: true,
                ..Default::default()
            }
        );
        assert_eq!(
            format_of("Maß"),
            RunFormat {
                underline: true,
                ..Default::default()
            }
        );
        assert_eq!(format_of("zweite"), RunFormat::default());
        assert_eq!(format_of("Zeile"), bold());
    }

    #[test]
    fn literal_unknown_brackets_and_malformed_tags_are_defined() {
        let body = "A [note] [b ]x[/b ] [b]unclosed and [i]open\n\nNext [i]a[/i][i]b[/i]\n\n[/b] stray and [i]open";
        let paragraphs = rich_paragraphs(body, &[]);
        assert_eq!(paragraphs.len(), 3);
        assert_eq!(
            flat(&paragraphs[0]),
            "A [note] [b ]x[/b ] unclosed and open"
        );
        assert_eq!(
            paragraphs[0].spans,
            vec![
                span("A [note] [b ]x[/b ] ", RunFormat::default()),
                span("unclosed and ", bold()),
                span(
                    "open",
                    RunFormat {
                        bold: true,
                        italic: true,
                        ..Default::default()
                    }
                ),
            ]
        );
        assert_eq!(
            paragraphs[1].spans,
            vec![span("Next ", RunFormat::default()), span("ab", italic())]
        );
        assert_eq!(
            paragraphs[2].spans,
            vec![
                span("stray and ", RunFormat::default()),
                span("open", italic())
            ]
        );
    }

    #[test]
    fn unclosed_styles_stop_at_the_paragraph_end() {
        let body = "[b]one\n\n[center]two\n\nthree";
        let paragraphs = rich_paragraphs(body, &[]);
        assert_eq!(paragraphs.len(), 3);
        assert_eq!(paragraphs[0].spans, vec![span("one", bold())]);
        assert!(!paragraphs[0].centered);
        assert_eq!(paragraphs[1].spans, vec![span("two", RunFormat::default())]);
        assert!(paragraphs[1].centered);
        assert_eq!(
            paragraphs[2].spans,
            vec![span("three", RunFormat::default())]
        );
        assert!(!paragraphs[2].centered);
    }

    #[test]
    fn inline_text_inside_a_whole_line_wrapper_keeps_its_mix() {
        let body = "[center][b]My [i]little[/i] Pony[/b][/center]\nPlain";
        let paragraphs = rich_paragraphs(body, &[]);
        assert_eq!(paragraphs.len(), 2);
        assert!(paragraphs[0].centered);
        assert_eq!(
            paragraphs[0].spans,
            vec![
                span("My ", bold()),
                span(
                    "little",
                    RunFormat {
                        bold: true,
                        italic: true,
                        ..Default::default()
                    }
                ),
                span(" Pony", bold()),
            ]
        );
        assert_eq!(flat(&paragraphs[1]), "Plain");
        assert!(!paragraphs[1].centered);
    }

    #[test]
    fn inline_tags_work_inside_words_and_on_single_word_lines() {
        let body = "hel[b]lo[/b]\n\n[i]one[/i]";
        let paragraphs = rich_paragraphs(body, &[]);
        assert_eq!(paragraphs.len(), 2);
        assert_eq!(
            paragraphs[0].spans,
            vec![span("hel", RunFormat::default()), span("lo", bold()),]
        );
        assert_eq!(flat(&paragraphs[0]), "hello");
        assert_eq!(paragraphs[1].spans, vec![span("one", italic())]);
    }

    #[test]
    fn center_inside_an_inline_paragraph_centers_it() {
        let body = "Vor [i]kursiv[/i] und [center]jetzt [b]fett[/b][/center] Ende";
        let paragraphs = rich_paragraphs(body, &[]);
        assert_eq!(paragraphs.len(), 1);
        let paragraph = &paragraphs[0];
        assert!(paragraph.centered);
        assert_eq!(flat(paragraph), "Vor kursiv und jetzt fett Ende");
        let format_of = |needle: &str| {
            paragraph
                .spans
                .iter()
                .find(|s| s.text.contains(needle))
                .unwrap()
                .format
        };
        assert_eq!(format_of("kursiv"), italic());
        assert_eq!(format_of("jetzt"), RunFormat::default());
        assert_eq!(format_of("fett"), bold());
        assert_eq!(format_of("Ende"), RunFormat::default());
    }

    #[test]
    fn paragraphs_handle_mixed_line_endings_and_blank_lines() {
        let body = "eins\r\nzwei\r\n\r\ndrei\n\nvier\rfünf\n\n\nsechs";
        let paragraphs = rich_paragraphs(body, &[]);
        let texts: Vec<String> = paragraphs.iter().map(|p| flat(p)).collect();
        assert_eq!(texts, vec!["eins\nzwei", "drei", "vier\nfünf", "sechs"]);
        assert!(paragraphs.iter().all(|p| !p.centered));
        assert_eq!(strip_format_tags(body), body);
    }

    #[test]
    fn strip_format_tags_removes_only_recognised_codes() {
        let body = "  a [note] [b ]x[/b ] [B]fett[/B] [i]k[/i]\r\n[u]u[/u]\r[center]c[/center] [UNKNOWN]\n";
        assert_eq!(
            strip_format_tags(body),
            "  a [note] [b ]x[/b ] fett k\r\nu\rc [UNKNOWN]\n"
        );
    }
}
