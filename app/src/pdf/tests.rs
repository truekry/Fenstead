//! Unit tests for the PDF writer.

use super::*;
use crate::model::Library;

fn sample() -> Story {
    Library::sample().stories[0].clone()
}

fn page_count(bytes: &[u8]) -> usize {
    let text = String::from_utf8_lossy(bytes);
    text.matches("/Type /Page ").count()
}

/// The drawing commands of one page's content stream.
fn object_stream(text: &str, object: usize) -> &str {
    let marker = format!("\n{object} 0 obj\n");
    let start = text.find(&marker).expect("object exists") + marker.len();
    let open = text[start..].find("stream\n").expect("stream") + start + 7;
    let close = text[open..].find("endstream").expect("end of stream") + open;
    &text[open..close]
}

/// Every bookmark in document order: its label and the page object it jumps to.
fn outline_entries(text: &str) -> Vec<(String, usize)> {
    let mut entries = Vec::new();
    let mut cursor = text.find("/Type /Outlines").expect("outline root");
    while let Some(at) = text[cursor..].find("/Title (") {
        let at = at + cursor;
        let end = text[at..]
            .find(") /Parent")
            .map(|offset| offset + at)
            .expect("title end");
        let label = text[at + 8..end].to_string();
        let dest_at = text[end..]
            .find("/Dest [")
            .map(|offset| offset + end)
            .expect("a destination");
        let page_object: usize = text[dest_at + 7..]
            .split_whitespace()
            .next()
            .expect("page object")
            .parse()
            .expect("a number");
        entries.push((label, page_object));
        cursor = dest_at;
    }
    entries
}

/// A drawn text run from a PDF content stream: text, font resource, x and y.
fn drawn_words(pdf: &str) -> Vec<(String, String, f32, f32)> {
    let mut runs = Vec::new();
    for line in pdf.lines() {
        if !line.starts_with("BT /F") || !line.ends_with(") Tj ET") {
            continue;
        }
        let open = line.find(" (").expect("text start");
        let close = line.rfind(") Tj ET").expect("text end");
        let tokens: Vec<&str> = line[..open].split_whitespace().collect();
        let text = line[open + 2..close]
            .replace("\\(", "(")
            .replace("\\)", ")")
            .replace("\\\\", "\\");
        runs.push((
            text,
            tokens[1].to_string(),
            tokens[8].parse().expect("x"),
            tokens[9].parse().expect("y"),
        ));
    }
    runs
}

fn drawn_text<'a>(
    runs: &'a [(String, String, f32, f32)],
    wanted: &str,
) -> &'a (String, String, f32, f32) {
    runs.iter()
        .find(|(text, _, _, _)| {
            text.trim() == wanted || text.split_whitespace().any(|w| w == wanted)
        })
        .unwrap_or_else(|| panic!("no drawn word {wanted:?}"))
}

fn font_face(font: &str) -> Face {
    match font {
        "/F1" => Face::Roman,
        "/F2" => Face::Bold,
        "/F3" => Face::Italic,
        "/F4" => Face::BoldItalic,
        other => panic!("unexpected font {other}"),
    }
}

#[test]
fn bookmarks_jump_to_the_page_a_chapter_starts_on() {
    let story = sample();
    let text = String::from_utf8_lossy(&story_pdf(&story)).into_owned();
    assert!(text.contains("/Type /Outlines"));
    assert!(text.contains("/PageMode /UseOutlines"));

    let root_at = text.find("/Type /Outlines").expect("outline root");
    let root_end = text[root_at..]
        .find(">>")
        .map(|offset| offset + root_at)
        .expect("root end");
    assert!(
        text[root_at..root_end].contains(&format!("/Count {} ", story.chapters.len() + 2)),
        "the outline should count the front matter and every chapter"
    );

    let entries = outline_entries(&text);
    assert_eq!(entries.len(), story.chapters.len() + 2);
    assert_eq!(entries[0].0, "Title");
    assert_eq!(entries[0].1, 8, "the title page is the first page");
    assert_eq!(entries[1].0, "Contents");
    assert_eq!(entries[1].1, 10, "the contents page comes second");
    for (index, chapter) in story.chapters.iter().enumerate() {
        let (label, page_object) = &entries[index + 2];
        assert!(
            label.starts_with(&format!("{} ", index + 1)),
            "bookmark {index} has the wrong number: {label:?}"
        );
        assert!(
            label.contains(chapter.title.as_str()),
            "no title in {label:?}"
        );
        let stream = object_stream(&text, page_object + 1);
        assert!(
            stream.contains(&format!("CHAPTER {}", index + 1)),
            "bookmark {} lands on the wrong page",
            index + 1
        );
    }
}

#[test]
fn the_contents_page_lists_every_chapter_and_is_clickable() {
    let story = sample();
    let text = String::from_utf8_lossy(&story_pdf(&story)).into_owned();
    assert!(text.contains("(Contents)"));
    for (index, chapter) in story.chapters.iter().enumerate() {
        assert!(
            text.contains(&format!("({:02})", index + 1)),
            "no number for chapter {}",
            index + 1
        );
        assert!(
            text.contains(chapter.title.as_str()),
            "no title for chapter {}",
            index + 1
        );
    }
    assert_eq!(text.matches("/Subtype /Link").count(), story.chapters.len());
    // The contents page comes right after the title page.
    let contents = object_stream(&text, 8 + 2 + 1);
    assert!(contents.contains("(Contents)"));
}

#[test]
fn a_single_chapter_story_skips_the_contents_page() {
    let mut story = sample();
    story.chapters.truncate(1);
    let text = String::from_utf8_lossy(&story_pdf(&story)).into_owned();
    assert!(!text.contains("(Contents)"));
    assert!(text.contains("/Type /Outlines"));
}

#[test]
fn many_chapters_run_the_contents_over_more_than_one_page() {
    let mut story = sample();
    while story.chapters.len() < 60 {
        let mut chapter = story.chapters[0].clone();
        chapter.title = format!("Chapter {}", story.chapters.len() + 1);
        story.chapters.push(chapter);
    }
    let bytes = story_pdf(&story);
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert_eq!(text.matches("/Subtype /Link").count(), story.chapters.len());
    assert_eq!(text.matches("(Contents) Tj").count(), 1);
    assert!(page_count(&bytes) > story.chapters.len());
}

#[test]
fn a_pdf_has_a_catalogue_the_right_pages_and_an_end() {
    let story = sample();
    let bytes = story_pdf(&story);
    assert!(bytes.starts_with(b"%PDF-1.4\n"));
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Type /Catalog"));
    assert!(text.contains("/BaseFont /Helvetica"));
    assert!(text.ends_with("%%EOF\n"));

    // A title page, then every chapter on a fresh page (some run over).
    let pages = page_count(&bytes);
    assert!(
        pages > story.chapters.len(),
        "only {pages} pages for {} chapters",
        story.chapters.len()
    );
    assert!(text.contains(&format!("/Count {pages} >>")));
    for number in 1..=story.chapters.len() {
        assert!(
            text.contains(&format!("CHAPTER {number}")),
            "chapter {number} is missing its heading"
        );
    }

    // The cross-reference table has to point at the table itself.
    let start = text.find("startxref").expect("startxref");
    let number: usize = text[start + 9..]
        .split_whitespace()
        .next()
        .expect("offset")
        .parse()
        .expect("number");
    assert_eq!(&bytes[number..number + 4], b"xref");
}

#[test]
fn chapter_titles_and_text_reach_the_pages() {
    let story = sample();
    let text = String::from_utf8_lossy(&story_pdf(&story)).into_owned();
    assert!(text.contains("The Lantern Coast"));
    assert!(text.contains("CHAPTER 1"));
    assert!(text.contains("The Tide Map"));
    assert!(text.contains("Her mother's house had no door."));
}

#[test]
fn umlauts_are_written_in_windows_1252() {
    let mut story = sample();
    story.chapters[0].title = "Grüße".to_string();
    story.chapters[0].body = "Über den Wellen, äußerlich ruhig.".to_string();
    let bytes = story_pdf(&story);
    let text = bytes.as_slice();
    assert!(
        text.windows(5).any(|w| w == b"Gr\xFC\xDFe"),
        "the title should travel as 0xFC and 0xDF"
    );
    assert!(text.windows(4).any(|w| w == b"\xDCber"));
}

#[test]
fn a_long_chapter_runs_over_several_pages() {
    let mut story = sample();
    story.chapters = vec![story.chapters[0].clone()];
    story.chapters[0].body = "word ".repeat(4000);
    let bytes = story_pdf(&story);
    assert!(
        page_count(&bytes) > 4,
        "4000 words should not fit on four pages"
    );
}

#[test]
fn lines_never_exceed_the_measure() {
    let text =
        "A long sentence with many ordinary words, meant to wrap over several lines. ".repeat(6);
    for line in wrap(&text, BODY_SIZE, text_width(), Face::Roman) {
        assert!(
            measure(&line, BODY_SIZE, Face::Roman) <= text_width() + 0.01,
            "line was {line:?}"
        );
    }
}

#[test]
fn a_word_wider_than_the_line_is_broken() {
    let word = "x".repeat(300);
    let lines = wrap(&word, BODY_SIZE, text_width(), Face::Roman);
    assert!(lines.len() > 1);
}

#[test]
fn long_words_after_prose_stay_within_the_margin() {
    let word = "ÄW".repeat(150);
    let lines = wrap(
        &format!("Link: {word} end"),
        BODY_SIZE,
        text_width(),
        Face::Roman,
    );
    assert_eq!(lines.concat().replace(' ', ""), format!("Link:{word}end"));
    for line in lines {
        assert!(measure(&line, BODY_SIZE, Face::Roman) <= text_width() + 0.01);
    }
}

#[test]
fn paragraphs_keep_blank_line_breaks_only() {
    let blocks = paragraphs("First line\nstill first.\n\nSecond block.");
    assert_eq!(blocks, vec!["First line still first.", "Second block."]);
}

#[test]
fn centered_bbcode_lines_keep_their_own_face_and_position() {
    let mut story = sample();
    story.chapters.truncate(1);
    let chapter = &mut story.chapters[0];
    chapter.body = "Ufer\r\n[center][b]My little Pony[/b][/center]\r\n[center][i]Inquisition[/i][/center]\r\nDanach".into();
    let end = chapter.body.chars().count();
    chapter.formats = vec![crate::model::FormatRun {
        start: end - 6,
        end,
        format: crate::model::RunFormat {
            italic: true,
            ..Default::default()
        },
    }];
    let bytes = story_pdf(&story);
    let pdf = String::from_utf8_lossy(&bytes);
    for tag in ["[center]", "[/center]", "[b]", "[/b]", "[i]", "[/i]"] {
        assert!(!pdf.contains(tag));
    }
    let runs = drawn_words(&pdf);
    let coast = drawn_text(&runs, "Ufer");
    let my = drawn_text(&runs, "My");
    let pony = drawn_text(&runs, "Pony");
    let inquisition = drawn_text(&runs, "Inquisition");
    let danach = drawn_text(&runs, "Danach");
    assert!(font_face(&coast.1) == Face::Roman);
    assert!(font_face(&my.1) == Face::Bold);
    assert!(font_face(&pony.1) == Face::Bold);
    assert!(font_face(&inquisition.1) == Face::Italic);
    assert!(font_face(&danach.1) == Face::Italic);
    assert!((coast.2 - MARGIN_LEFT).abs() < 0.02);
    assert!((danach.2 - MARGIN_LEFT).abs() < 0.02);
    assert!(coast.3 > my.3 && my.3 > inquisition.3 && inquisition.3 > danach.3);

    // The bold line is split into styled words but stays centered as a line.
    let mut spans: Vec<&(String, String, f32, f32)> = runs
        .iter()
        .filter(|(_, _, _, y)| (*y - my.3).abs() < 0.001)
        .collect();
    spans.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    let line: String = spans.iter().map(|(text, _, _, _)| text.as_str()).collect();
    assert_eq!(line, "My little Pony");
    let width: f32 = spans
        .iter()
        .map(|(text, font, _, _)| measure(text, BODY_SIZE, font_face(font)))
        .sum();
    let x = spans[0].2;
    assert!((x + width / 2.0 - PAGE_WIDTH / 2.0).abs() < 0.05);
    let italic_width = measure("Inquisition", BODY_SIZE, Face::Italic);
    assert!((inquisition.2 + italic_width / 2.0 - PAGE_WIDTH / 2.0).abs() < 0.05);
}

#[test]
fn literal_brackets_survive_while_inline_and_unclosed_tags_format() {
    let mut story = sample();
    story.chapters.truncate(1);
    story.chapters[0].formats.clear();
    story.chapters[0].body =
        "A [note]\ncontinues.\n\n[center]unclosed\n\n[b]one[/b] [b]two[/b]".into();
    let bytes = story_pdf(&story);
    let pdf = String::from_utf8_lossy(&bytes);
    assert!(pdf.contains("(A [note] continues.)"));
    for tag in ["[center]", "[/center]", "[b]", "[/b]"] {
        assert!(!pdf.contains(tag), "known tag {tag} leaked");
    }
    let runs = drawn_words(&pdf);
    let unclosed = drawn_text(&runs, "unclosed");
    assert!(font_face(&unclosed.1) == Face::Roman);
    let width = measure("unclosed", BODY_SIZE, Face::Roman);
    assert!((unclosed.2 + width / 2.0 - PAGE_WIDTH / 2.0).abs() < 0.05);
    assert!(font_face(&drawn_text(&runs, "one").1) == Face::Bold);
    assert!(font_face(&drawn_text(&runs, "two").1) == Face::Bold);
}

#[test]
fn a_bold_word_renders_f2() {
    let mut story = sample();
    story.chapters.truncate(1);
    story.chapters[0].body = "Hello bold world.".to_string();
    story.chapters[0].formats = vec![crate::model::FormatRun {
        start: 6,
        end: 10,
        format: crate::model::RunFormat {
            bold: true,
            ..Default::default()
        },
    }];
    let text = String::from_utf8_lossy(&story_pdf(&story)).into_owned();
    assert!(text.contains("/F2"));
    assert!(text.contains("bold"));
}

#[test]
fn an_italic_word_renders_f3() {
    let mut story = sample();
    story.chapters.truncate(1);
    story.chapters[0].body = "Hello italic world.".to_string();
    story.chapters[0].formats = vec![crate::model::FormatRun {
        start: 6,
        end: 12,
        format: crate::model::RunFormat {
            italic: true,
            ..Default::default()
        },
    }];
    let text = String::from_utf8_lossy(&story_pdf(&story)).into_owned();
    assert!(text.contains("/F3"));
    assert!(text.contains("italic"));
}

#[test]
fn an_underlined_word_renders_an_underline_line() {
    let mut story = sample();
    story.chapters.truncate(1);
    story.chapters[0].body = "Hello under world.".to_string();
    story.chapters[0].formats = vec![crate::model::FormatRun {
        start: 6,
        end: 11,
        format: crate::model::RunFormat {
            underline: true,
            ..Default::default()
        },
    }];
    let bytes = story_pdf(&story);
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.contains(" m "));
    assert!(text.contains(" l S"));
    assert!(bytes.starts_with(b"%PDF-1.4\n"));
    assert!(text.ends_with("%%EOF\n"));
}

#[test]
fn a_cover_becomes_the_first_page_and_an_image_object() {
    let story = sample();
    let without = page_count(&story_pdf(&story));
    let mut jpeg = Vec::new();
    let cover = image::RgbImage::new(123, 187);
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .encode_image(&cover)
        .expect("cover jpeg");
    let bytes = story_pdf_with_cover(&story, Some(&jpeg));
    let text = String::from_utf8_lossy(&bytes).into_owned();

    assert_eq!(page_count(&bytes), without + 1);
    assert!(text.contains("/Subtype /Image"));
    assert!(text.contains("/Filter /DCTDecode"));
    assert!(text.contains("/Width 123"));
    assert!(text.contains("/Height 187"));
    assert!(text.contains("/XObject << /CoverImage"));
    // Page 0 (object 8) uses stream object 9, and that stream draws the cover.
    assert!(object_stream(&text, 9).contains("/CoverImage Do"));
    assert!(bytes.windows(jpeg.len()).any(|window| window == jpeg));
}

#[test]
fn an_empty_story_with_a_cover_still_builds_a_valid_pdf() {
    let mut story = sample();
    story.chapters.clear();
    let mut jpeg = Vec::new();
    let cover = image::RgbImage::new(123, 187);
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .encode_image(&cover)
        .expect("cover jpeg");
    let bytes = story_pdf_with_cover(&story, Some(&jpeg));
    let text = String::from_utf8_lossy(&bytes);

    assert_eq!(page_count(&bytes), 2, "cover and title page");
    assert!(text.contains("/Subtype /Image"));
    assert!(text.contains("/XObject << /CoverImage"));
    assert!(text.contains("/Size 13"));
    assert!(text.contains("12 0 obj"));
    assert!(bytes.ends_with(b"%%EOF\n"));
    // The xref entries point at their own objects even without an outline.
    let xref_at = text.find("xref\n0 ").expect("xref");
    let mut lines = text[xref_at..].lines().skip(3);
    for expected in 1..=12 {
        let line = lines.next().expect("xref entry");
        let offset: usize = line[..10].parse().expect("offset");
        let starts = format!("{expected} 0 obj\n");
        assert!(bytes[offset..].starts_with(starts.as_bytes()));
    }
}
