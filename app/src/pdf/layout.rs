//! Filling pages: the title page, the contents, the chapter text and the entry point.

use super::*;
use crate::model::RunFormat;

/// One finished page: what is drawn on it, and where it can be clicked.
#[derive(Default)]
pub(crate) struct Page {
    ops: Vec<u8>,
    links: Vec<Link>,
}

/// A clickable row on the contents page that jumps to a chapter.
pub(crate) struct Link {
    page: usize,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}

pub(crate) struct Doc {
    title: String,
    pages: Vec<Page>,
    ops: Vec<u8>,
    links: Vec<Link>,
    y: f32,
    /// A JPEG cover, drawn as page 0 by `story_pdf_with_cover`.
    cover: Option<Vec<u8>>,
    /// The cover's real pixel size, read from its JPEG header.
    cover_size: Option<(u32, u32)>,
}

#[derive(Clone)]
struct Piece {
    text: String,
    format: RunFormat,
}

#[derive(Default)]
struct ProseLine {
    parts: Vec<Piece>,
    width: f32,
}

impl ProseLine {
    fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    fn push_text(&mut self, text: &str, format: RunFormat) {
        if text.is_empty() {
            return;
        }
        let width = measure(text, BODY_SIZE, face_for(format));
        if let Some(last) = self.parts.last_mut() {
            if last.format == format {
                last.text.push_str(text);
                self.width += width;
                return;
            }
        }
        self.parts.push(Piece {
            text: text.to_string(),
            format,
        });
        self.width += width;
    }

    fn push_char(&mut self, ch: char, format: RunFormat) {
        let mut buffer = [0u8; 4];
        let width = measure(ch.encode_utf8(&mut buffer), BODY_SIZE, face_for(format));
        if let Some(last) = self.parts.last_mut() {
            if last.format == format {
                last.text.push(ch);
                self.width += width;
                return;
            }
        }
        self.parts.push(Piece {
            text: ch.to_string(),
            format,
        });
        self.width += width;
    }
}

fn face_for(format: RunFormat) -> Face {
    match (format.bold, format.italic) {
        (true, true) => Face::BoldItalic,
        (true, false) => Face::Bold,
        (false, true) => Face::Italic,
        _ => Face::Roman,
    }
}

fn append_word_char(word: &mut Vec<Piece>, ch: char, format: RunFormat) {
    if let Some(last) = word.last_mut() {
        if last.format == format {
            last.text.push(ch);
            return;
        }
    }
    word.push(Piece {
        text: ch.to_string(),
        format,
    });
}

fn paragraph_words(spans: &[RichSpan]) -> Vec<Vec<Piece>> {
    let mut words = Vec::new();
    let mut word: Vec<Piece> = Vec::new();
    for span in spans {
        for ch in span.text.chars() {
            if ch.is_whitespace() {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            } else {
                append_word_char(&mut word, ch, span.format);
            }
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

fn pieces_width(parts: &[Piece]) -> f32 {
    parts
        .iter()
        .map(|part| measure(&part.text, BODY_SIZE, face_for(part.format)))
        .sum()
}

/// Wrap words that may each mix several formats. Spaces are one ordinary
/// space, long words break by character without losing their styles.
fn wrap_paragraph(words: &[Vec<Piece>]) -> Vec<ProseLine> {
    let mut lines = Vec::new();
    let mut current = ProseLine::default();
    let max = text_width();
    let space_w = measure(" ", BODY_SIZE, Face::Roman);
    for word in words {
        let word_width = pieces_width(word);
        if !current.is_empty() {
            if current.width + space_w + word_width <= max {
                current.push_text(" ", RunFormat::default());
                for part in word {
                    current.push_text(&part.text, part.format);
                }
                continue;
            }
            lines.push(std::mem::take(&mut current));
        }
        if word_width <= max {
            for part in word {
                current.push_text(&part.text, part.format);
            }
            continue;
        }
        for part in word {
            for ch in part.text.chars() {
                let mut buffer = [0u8; 4];
                let advance = measure(
                    ch.encode_utf8(&mut buffer),
                    BODY_SIZE,
                    face_for(part.format),
                );
                if current.width + advance > max && !current.is_empty() {
                    lines.push(std::mem::take(&mut current));
                }
                current.push_char(ch, part.format);
            }
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

impl Doc {
    fn new(title: &str) -> Self {
        Self {
            title: title.trim().to_string(),
            pages: Vec::new(),
            ops: Vec::new(),
            links: Vec::new(),
            y: PAGE_HEIGHT - MARGIN_TOP,
            cover: None,
            cover_size: None,
        }
    }

    /// A page that is only the cover image, fitted inside the A4 frame without
    /// changing its ratio.
    fn cover_page(&mut self, size: (u32, u32)) {
        let scale = (PAGE_WIDTH / size.0 as f32).min(PAGE_HEIGHT / size.1 as f32);
        let width = size.0 as f32 * scale;
        let height = size.1 as f32 * scale;
        let x = (PAGE_WIDTH - width) / 2.0;
        let y = (PAGE_HEIGHT - height) / 2.0;
        let ops = format!("q {width:.2} 0 0 {height:.2} {x:.2} {y:.2} cm /CoverImage Do Q\n")
            .into_bytes();
        self.pages.push(Page {
            ops,
            links: Vec::new(),
        });
        self.y = PAGE_HEIGHT - MARGIN_TOP;
    }

    fn title_page(&mut self, story: &Story) {
        self.new_page();
        let size = 27.0;
        let leading = size * 1.24;
        let lines = wrap(&story.title, size, text_width(), Face::Bold);
        let count = lines.len().max(1) as f32;
        let mut y = PAGE_HEIGHT * 0.56 + (count - 1.0) * leading * 0.5;
        for line in &lines {
            self.text_centered(y, size, Face::Bold, line);
            y -= leading;
        }
        if lines.is_empty() {
            y -= leading;
        }
        let premise = story.premise.trim();
        if !premise.is_empty() {
            y -= 22.0;
            self.horizontal_rule(y, 84.0);
            y -= 30.0;
            let size = 12.5;
            let leading = size * 1.55;
            for line in wrap(premise, size, text_width() - 90.0, Face::Italic) {
                self.text_centered(y, size, Face::Italic, &line);
                y -= leading;
            }
        }
    }

    fn chapter_heading(&mut self, number: usize, title: &str) {
        self.text_at(
            MARGIN_LEFT,
            self.y,
            9.0,
            Face::Bold,
            &format!("CHAPTER {number}"),
        );
        self.y -= 30.0;
        for line in wrap(title, HEADING_SIZE, text_width(), Face::Bold) {
            self.text_at(MARGIN_LEFT, self.y, HEADING_SIZE, Face::Bold, &line);
            self.y -= HEADING_LEADING;
        }
        self.y -= 4.0;
        self.horizontal_rule(self.y, text_width());
        self.y -= 26.0;
    }

    fn chapter_body(&mut self, body: &str, formats: &[crate::model::FormatRun]) {
        for paragraph in rich_paragraphs(body, formats) {
            let words = paragraph_words(&paragraph.spans);
            let lines = wrap_paragraph(&words);
            if lines.is_empty() {
                continue;
            }
            for (index, line) in lines.iter().enumerate() {
                self.ensure_prose_line(index, lines.len());
                let mut x = if paragraph.centered {
                    ((PAGE_WIDTH - line.width) / 2.0).max(MARGIN_LEFT)
                } else {
                    MARGIN_LEFT
                };
                for part in &line.parts {
                    let face = face_for(part.format);
                    let width = measure(&part.text, BODY_SIZE, face);
                    self.text_at(x, self.y, BODY_SIZE, face, &part.text);
                    if part.format.underline {
                        self.ops.extend_from_slice(
                            format!(
                                "0 g 0.7 w {x:.2} {:.2} m {:.2} {:.2} l S\n",
                                self.y - 2.0,
                                x + width,
                                self.y - 2.0
                            )
                            .as_bytes(),
                        );
                    }
                    x += width;
                }
                self.y -= BODY_LEADING;
            }
            self.y -= PARAGRAPH_GAP;
        }
    }

    // Keep both the first and last pair together. Three lines must stay together.
    fn ensure_prose_line(&mut self, index: usize, total: usize) {
        let needed = if index == 0 && total == 3 {
            3
        } else if (index == 0 && total > 1) || index + 2 == total {
            2
        } else {
            1
        };
        self.ensure(BODY_LEADING * needed as f32);
    }

    fn ensure(&mut self, height: f32) {
        if self.y - height < MARGIN_BOTTOM {
            self.new_page();
        }
    }

    fn new_page(&mut self) {
        if !self.ops.is_empty() {
            self.close_page();
        }
        self.y = PAGE_HEIGHT - MARGIN_TOP;
    }

    fn close_page(&mut self) {
        let number = self.pages.len() + 1;
        self.push_footer(number);
        self.pages.push(Page {
            ops: std::mem::take(&mut self.ops),
            links: std::mem::take(&mut self.links),
        });
    }

    fn push_footer(&mut self, number: usize) {
        let label = format!("{} · {}", self.title, number);
        let size = 8.5;
        let x = ((PAGE_WIDTH - measure(&label, size, Face::Roman)) / 2.0).max(MARGIN_LEFT);
        self.ops.extend_from_slice(
            format!(
                "BT /{} {size} Tf 1 0 0 1 {x:.2} {FOOTER_Y} Tm 0.55 g (",
                Face::Roman.resource()
            )
            .as_bytes(),
        );
        escape_into(&mut self.ops, &label);
        self.ops.extend_from_slice(b") Tj ET\n");
    }

    /// Finish the page being drawn and leave an empty one in its place, to be
    /// filled once the chapters know their pages. Returns the page's index.
    fn reserve_page(&mut self) -> usize {
        if !self.ops.is_empty() {
            self.close_page();
        }
        let index = self.pages.len();
        self.pages.push(Page::default());
        self.y = PAGE_HEIGHT - MARGIN_TOP;
        index
    }

    fn text_at(&mut self, x: f32, y: f32, size: f32, face: Face, text: &str) {
        self.ops.extend_from_slice(
            format!(
                "BT /{} {size:.2} Tf 1 0 0 1 {x:.2} {y:.2} Tm 0 g (",
                face.resource()
            )
            .as_bytes(),
        );
        escape_into(&mut self.ops, text);
        self.ops.extend_from_slice(b") Tj ET\n");
    }

    fn text_centered(&mut self, y: f32, size: f32, face: Face, text: &str) {
        let x = ((PAGE_WIDTH - measure(text, size, face)) / 2.0).max(MARGIN_LEFT);
        self.text_at(x, y, size, face, text);
    }

    fn horizontal_rule(&mut self, y: f32, width: f32) {
        let x = (PAGE_WIDTH - width) / 2.0;
        self.ops.extend_from_slice(
            format!(
                "0.72 g 0.7 w {x:.2} {y:.2} m {:.2} {y:.2} l S 0 g\n",
                x + width
            )
            .as_bytes(),
        );
    }

    fn begin_contents_page(&mut self, first: bool) {
        self.ops.clear();
        self.links.clear();
        let top = PAGE_HEIGHT - MARGIN_TOP;
        if first {
            self.text_at(MARGIN_LEFT, top - 8.0, 22.0, Face::Bold, "Contents");
            self.horizontal_rule(top - 26.0, text_width());
            self.y = top - 60.0;
        } else {
            self.y = top - 20.0;
        }
    }

    /// Write the contents onto the pages reserved for it. Every row points at
    /// the page its chapter really starts on, and is clickable.
    fn fill_contents(
        &mut self,
        slots: &[usize],
        layout: &[usize],
        story: &Story,
        starts: &[usize],
    ) {
        if slots.is_empty() {
            return;
        }
        if !self.ops.is_empty() {
            self.close_page();
        }
        let mut index = 0usize;
        for (page, per_page) in layout.iter().enumerate() {
            self.begin_contents_page(page == 0);
            for _ in 0..*per_page {
                let chapter = &story.chapters[index];
                let row = self.y;
                let number = format!("{:02}", index + 1);
                let page_text = format!("{}", starts[index] + 1);
                let page_x = PAGE_WIDTH - MARGIN_RIGHT - measure(&page_text, 11.0, Face::Roman);
                self.text_at(MARGIN_LEFT, row, 9.5, Face::Bold, &number);
                let title_x = MARGIN_LEFT + 30.0;
                let title = fit(chapter.title.trim(), 12.5, page_x - title_x - 24.0);
                self.text_at(title_x, row, 12.5, Face::Roman, &title);
                self.text_at(page_x, row, 11.0, Face::Roman, &page_text);
                self.links.push(Link {
                    page: starts[index],
                    x0: MARGIN_LEFT - 6.0,
                    y0: row - 5.0,
                    x1: PAGE_WIDTH - MARGIN_RIGHT + 6.0,
                    y1: row + 12.0,
                });
                self.y -= ENTRY_LEADING;
                index += 1;
            }
            let number = slots[page] + 1;
            self.push_footer(number);
            let filled = Page {
                ops: std::mem::take(&mut self.ops),
                links: std::mem::take(&mut self.links),
            };
            self.pages[slots[page]] = filled;
        }
    }

    fn finish(mut self, outline: &[(String, usize)]) -> Vec<u8> {
        if !self.ops.is_empty() {
            self.close_page();
        }
        let cover = self.cover.as_deref().zip(self.cover_size);
        assemble(&self.title, &self.pages, outline, cover)
    }
}

/// How many chapter rows fit on each contents page. The same numbers drive the
/// drawing, so the reserved slots always match what gets written.
pub(crate) fn contents_layout(chapters: usize) -> Vec<usize> {
    let top = PAGE_HEIGHT - MARGIN_TOP;
    let mut layout = Vec::new();
    let mut left = chapters;
    let mut y = top - 60.0;
    while left > 0 {
        let mut count = 0;
        let mut cursor = y;
        while left > 0 && cursor - 16.0 >= MARGIN_BOTTOM {
            count += 1;
            left -= 1;
            cursor -= ENTRY_LEADING;
        }
        if count == 0 {
            break;
        }
        layout.push(count);
        y = top - 20.0;
    }
    layout
}

pub(crate) fn assemble(
    title: &str,
    pages: &[Page],
    outline: &[(String, usize)],
    cover: Option<(&[u8], (u32, u32))>,
) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    // The binary comment marks the file as binary for transfer tools.
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets: Vec<usize> = Vec::new();

    // Object numbers are fixed before anything is written, because a page has
    // to name the link annotations that belong to it.
    let page_object = |index: usize| 8 + index * 2;
    let outline_root = 8 + pages.len() * 2;
    let outline_first = outline_root + 1;
    let link_start = if outline.is_empty() {
        outline_root
    } else {
        outline_first + outline.len()
    };
    let mut link_numbers = Vec::with_capacity(pages.len());
    let mut next_link = link_start;
    for page in pages {
        link_numbers.push(next_link);
        next_link += page.links.len();
    }
    // The cover image sits after every page and link object.
    let cover_object = cover.map(|_| next_link);

    let mut catalog = String::from("<< /Type /Catalog /Pages 2 0 R");
    if !outline.is_empty() {
        catalog.push_str(&format!(
            " /Outlines {outline_root} 0 R /PageMode /UseOutlines"
        ));
    }
    catalog.push_str(" >>");
    push_object(&mut out, &mut offsets, 1, catalog.as_bytes());

    let kids: Vec<String> = (0..pages.len())
        .map(|index| format!("{} 0 R", page_object(index)))
        .collect();
    push_object(
        &mut out,
        &mut offsets,
        2,
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        )
        .as_bytes(),
    );
    push_object(
        &mut out,
        &mut offsets,
        3,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
    );
    push_object(
        &mut out,
        &mut offsets,
        4,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>",
    );
    push_object(
        &mut out,
        &mut offsets,
        5,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Oblique /Encoding /WinAnsiEncoding >>",
    );
    push_object(
        &mut out,
        &mut offsets,
        6,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-BoldOblique /Encoding /WinAnsiEncoding >>",
    );

    let mut info = b"<< /Producer (Fenstead) /Creator (Fenstead) /Title (".to_vec();
    escape_into(&mut info, title);
    info.extend_from_slice(b") >>");
    push_object(&mut out, &mut offsets, 7, &info);

    for (index, page) in pages.iter().enumerate() {
        let object = page_object(index);
        let stream = object + 1;
        let mut resources = String::from("/Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R /F4 6 0 R >>");
        if index == 0 {
            if let Some(cover_object) = cover_object {
                resources.push_str(&format!(" /XObject << /CoverImage {cover_object} 0 R >>"));
            }
        }
        let mut body = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] \
             /Resources << {resources} >> \
             /Contents {stream} 0 R"
        );
        if !page.links.is_empty() {
            let refs: Vec<String> = (0..page.links.len())
                .map(|offset| format!("{} 0 R", link_numbers[index] + offset))
                .collect();
            body.push_str(&format!(" /Annots [{}]", refs.join(" ")));
        }
        body.push_str(" >>");
        push_object(&mut out, &mut offsets, object, body.as_bytes());

        let content = &page.ops;
        let mut stream_body = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        stream_body.extend_from_slice(content);
        if !content.ends_with(b"\n") {
            stream_body.push(b'\n');
        }
        stream_body.extend_from_slice(b"endstream");
        push_object(&mut out, &mut offsets, stream, &stream_body);
    }

    if !outline.is_empty() {
        push_object(
            &mut out,
            &mut offsets,
            outline_root,
            format!(
                "<< /Type /Outlines /First {outline_first} 0 R /Last {} 0 R /Count {} >>",
                outline_first + outline.len() - 1,
                outline.len()
            )
            .as_bytes(),
        );
        for (index, (label, page)) in outline.iter().enumerate() {
            let number = outline_first + index;
            let mut body = b"<< /Title (".to_vec();
            escape_into(&mut body, label);
            body.extend_from_slice(format!(") /Parent {outline_root} 0 R").as_bytes());
            if index > 0 {
                body.extend_from_slice(format!(" /Prev {} 0 R", number - 1).as_bytes());
            }
            if index + 1 < outline.len() {
                body.extend_from_slice(format!(" /Next {} 0 R", number + 1).as_bytes());
            }
            body.extend_from_slice(format!(" /Dest {}", dest(page_object(*page))).as_bytes());
            body.extend_from_slice(b" >>");
            push_object(&mut out, &mut offsets, number, &body);
        }
    }

    for (index, page) in pages.iter().enumerate() {
        for (offset, link) in page.links.iter().enumerate() {
            let number = link_numbers[index] + offset;
            let body = format!(
                "<< /Type /Annot /Subtype /Link /Rect [{:.2} {:.2} {:.2} {:.2}] \
                 /Border [0 0 0] /Dest {} >>",
                link.x0,
                link.y0,
                link.x1,
                link.y1,
                dest(page_object(link.page))
            );
            push_object(&mut out, &mut offsets, number, body.as_bytes());
        }
    }

    if let (Some(number), Some((cover, (cover_width, cover_height)))) = (cover_object, cover) {
        let mut body = format!(
            "<< /Type /XObject /Subtype /Image /Width {cover_width} /Height {cover_height} \
             /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            cover.len()
        )
        .into_bytes();
        body.extend_from_slice(cover);
        body.extend_from_slice(b"\nendstream");
        push_object(&mut out, &mut offsets, number, &body);
    }

    let xref_at = out.len();
    let count = offsets.len() + 1;
    out.extend_from_slice(format!("xref\n0 {count}\n").as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for offset in &offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {count} /Root 1 0 R /Info 7 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
        )
        .as_bytes(),
    );
    out
}

/// The whole story as one PDF: a title page, a contents page, then every
/// chapter. Each chapter also gets a bookmark, so a reader can jump straight
/// from the index to the page it starts on.
#[cfg(test)]
pub fn story_pdf(story: &Story) -> Vec<u8> {
    story_pdf_with_cover(story, None)
}

/// The whole story as one PDF, with an optional JPEG cover as page 0. The
/// cover keeps its ratio and is centred inside the A4 page.
pub fn story_pdf_with_cover(story: &Story, cover: Option<&[u8]>) -> Vec<u8> {
    let mut doc = Doc::new(&story.title);
    let cover_size = cover.and_then(crate::model::jpeg_dimensions);
    let has_cover = cover_size.is_some();
    doc.cover = if has_cover {
        cover.map(|bytes| bytes.to_vec())
    } else {
        None
    };
    doc.cover_size = cover_size;
    if let Some(size) = cover_size {
        doc.cover_page(size);
    }
    doc.title_page(story);
    if story.chapters.is_empty() {
        return doc.finish(&[]);
    }

    // A contents page has to name the page each chapter begins on, so its
    // pages are reserved before the chapters are laid out and filled after.
    let layout = if story.chapters.len() > 1 {
        contents_layout(story.chapters.len())
    } else {
        Vec::new()
    };
    let slots: Vec<usize> = layout.iter().map(|_| doc.reserve_page()).collect();

    let mut starts = Vec::new();
    for (index, chapter) in story.chapters.iter().enumerate() {
        doc.new_page();
        starts.push(doc.pages.len());
        doc.chapter_heading(index + 1, &chapter.title);
        doc.chapter_body(&chapter.body, &chapter.formats);
    }
    doc.fill_contents(&slots, &layout, story, &starts);

    // The front matter gets its own bookmarks; without them a reader treats
    // the title and contents pages as the beginning of chapter one.
    let title_page = usize::from(has_cover);
    let mut outline: Vec<(String, usize)> = Vec::new();
    if has_cover {
        outline.push(("Cover".to_string(), 0));
    }
    outline.push(("Title".to_string(), title_page));
    if !layout.is_empty() {
        outline.push(("Contents".to_string(), title_page + 1));
    }
    outline.extend(story.chapters.iter().enumerate().map(|(index, chapter)| {
        (
            format!("{} · {}", index + 1, chapter.title.trim()),
            starts[index],
        )
    }));
    doc.finish(&outline)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_break_never_isolates_the_last_line() {
        for (total, remaining, before_break) in [(3, 2, 0), (4, 3, 2), (5, 4, 3)] {
            let mut doc = Doc::new("Test");
            doc.y = MARGIN_BOTTOM + BODY_LEADING * remaining as f32 + 0.1;
            for i in 0..total {
                let old_y = doc.y;
                doc.ensure_prose_line(i, total);
                assert_eq!(doc.y > old_y, i == before_break);
                doc.y -= BODY_LEADING;
            }
        }
    }

    #[test]
    fn an_empty_outline_still_numbers_links_and_cover_without_gaps() {
        let pages = vec![Page {
            ops: b"q Q\n".to_vec(),
            links: vec![Link {
                page: 0,
                x0: 10.0,
                y0: 20.0,
                x1: 30.0,
                y1: 40.0,
            }],
        }];
        let jpeg = b"\xFF\xD8\xFF\xD9";
        let bytes = assemble("Title", &pages, &[], Some((&jpeg[..], (2, 2))));
        let text = String::from_utf8_lossy(&bytes);

        assert!(!text.contains("/Type /Outlines"));
        assert!(text.contains("/Subtype /Link"));
        assert!(text.contains("/Subtype /Image"));
        // Object numbers are consecutive: 1..=11 (cover image is object 11).
        assert!(text.contains("11 0 obj"));
        assert!(text.contains("/Size 12"));
        assert!(bytes.ends_with(b"%%EOF\n"));

        // Every xref entry except object 0 must point at its own "N 0 obj".
        let xref_at = text.find("xref\n0 ").expect("xref");
        let mut lines = text[xref_at..].lines().skip(3);
        for expected in 1..=11 {
            let line = lines.next().expect("xref line");
            let offset: usize = line[..10].parse().expect("offset");
            let starts = format!("{expected} 0 obj\n");
            assert!(
                bytes[offset..].starts_with(starts.as_bytes()),
                "object {expected} does not start at {offset}"
            );
        }
    }

    #[derive(Clone)]
    struct TextDraw {
        text: String,
        face: &'static str,
        x: f32,
        y: f32,
    }

    fn text_draws(ops: &[u8]) -> Vec<TextDraw> {
        let ops = String::from_utf8_lossy(ops);
        let mut draws = Vec::new();
        for line in ops.lines() {
            if !line.starts_with("BT /") || !line.ends_with(") Tj ET") {
                continue;
            }
            let open = line.find(" (").expect("text start");
            let close = line.rfind(") Tj ET").expect("text end");
            let tokens: Vec<&str> = line[..open].split_whitespace().collect();
            let face = match tokens[1] {
                "/F1" => "Roman",
                "/F2" => "Bold",
                "/F3" => "Italic",
                "/F4" => "BoldItalic",
                other => panic!("unexpected font {other}"),
            };
            let x = tokens[8].parse().expect("x");
            let y = tokens[9].parse().expect("y");
            let text = line[open + 2..close]
                .replace("\\(", "(")
                .replace("\\)", ")")
                .replace("\\\\", "\\");
            draws.push(TextDraw { text, face, x, y });
        }
        draws
    }

    /// Runs on one baseline, in drawing order.
    fn drawn_lines(draws: Vec<TextDraw>) -> Vec<Vec<TextDraw>> {
        let mut lines: Vec<Vec<TextDraw>> = Vec::new();
        for draw in draws {
            if let Some(last) = lines.last() {
                if let Some(first) = last.first() {
                    if (first.y - draw.y).abs() < 0.001 {
                        lines.last_mut().unwrap().push(draw);
                        continue;
                    }
                }
            }
            lines.push(vec![draw]);
        }
        lines
    }

    fn line_text(line: &[TextDraw]) -> String {
        line.iter().map(|draw| draw.text.as_str()).collect()
    }

    fn line_width(line: &[TextDraw]) -> f32 {
        line.iter()
            .map(|draw| {
                let face = match draw.face {
                    "Roman" => Face::Roman,
                    "Bold" => Face::Bold,
                    "Italic" => Face::Italic,
                    _ => Face::BoldItalic,
                };
                measure(&draw.text, BODY_SIZE, face)
            })
            .sum()
    }

    fn underlines(ops: &[u8]) -> Vec<(f32, f32, f32)> {
        let ops = String::from_utf8_lossy(ops);
        ops.lines()
            .filter(|line| line.starts_with("0 g 0.7 w ") && line.ends_with(" l S"))
            .map(|line| {
                let tokens: Vec<&str> = line.split_whitespace().collect();
                (
                    tokens[4].parse().expect("start x"),
                    tokens[7].parse().expect("end x"),
                    tokens[5].parse().expect("y"),
                )
            })
            .collect()
    }

    fn word<'a>(draws: &'a [TextDraw], wanted: &str) -> &'a TextDraw {
        draws
            .iter()
            .find(|draw| draw.text.split_whitespace().any(|word| word == wanted))
            .unwrap_or_else(|| panic!("no drawn word {wanted:?}"))
    }

    #[test]
    fn inline_styles_mark_only_the_tagged_words() {
        let mut doc = Doc::new("Test");
        doc.chapter_body(
            "See [i]dinokm[/i], [i]drem[/i] and [i]lok[/i] with [u]underline[/u] now.",
            &[],
        );
        let draws = text_draws(&doc.ops);
        assert_eq!(word(&draws, "dinokm").face, "Italic");
        assert_eq!(word(&draws, "drem").face, "Italic");
        assert_eq!(word(&draws, "lok").face, "Italic");
        assert_eq!(word(&draws, ",").face, "Roman");
        assert_eq!(word(&draws, "and").face, "Roman");
        assert_eq!(word(&draws, "with").face, "Roman");
        assert_eq!(word(&draws, "now.").face, "Roman");

        let underline = word(&draws, "underline");
        assert_eq!(underline.face, "Roman");
        let marks = underlines(&doc.ops);
        assert_eq!(marks.len(), 1);
        assert!((marks[0].0 - underline.x).abs() < 0.02);
        let width = measure("underline", BODY_SIZE, Face::Roman);
        assert!((marks[0].1 - (underline.x + width)).abs() < 0.02);
        assert!((marks[0].2 - (underline.y - 2.0)).abs() < 0.02);
    }

    #[test]
    fn underlines_cover_exactly_the_marked_part_of_a_word() {
        let mut doc = Doc::new("Test");
        doc.chapter_body("x[u]under[/u]lined", &[]);
        let draws = text_draws(&doc.ops);
        let marked = word(&draws, "under");
        let plain = word(&draws, "lined");
        assert_eq!(marked.face, "Roman");
        assert_eq!(plain.face, "Roman");
        let marks = underlines(&doc.ops);
        assert_eq!(marks.len(), 1);
        assert!((marks[0].0 - marked.x).abs() < 0.02);
        let width = measure("under", BODY_SIZE, Face::Roman);
        assert!((marks[0].1 - (marked.x + width)).abs() < 0.02);
        assert!((marks[0].1 - plain.x).abs() < 0.02);
    }

    #[test]
    fn centered_paragraphs_keep_mixed_styles_and_blank_lines_separate_them() {
        let mut doc = Doc::new("Test");
        doc.chapter_body(
            "Plain line one\nsoft line two\n\n[center]Centered [b]bold[/b] text[/center]\n\nPlain end",
            &[],
        );
        let lines = drawn_lines(text_draws(&doc.ops));
        assert_eq!(lines.len(), 3);
        assert_eq!(line_text(&lines[0]), "Plain line one soft line two");
        assert!((lines[0][0].x - MARGIN_LEFT).abs() < 0.02);
        assert_eq!(line_text(&lines[1]), "Centered bold text");
        assert_eq!(word(&lines[1], "bold").face, "Bold");
        assert_eq!(word(&lines[1], "Centered").face, "Roman");
        let width = line_width(&lines[1]);
        let expected_x = (PAGE_WIDTH - width) / 2.0;
        assert!(expected_x > MARGIN_LEFT);
        assert!((lines[1][0].x - expected_x).abs() < 0.02);
        assert!((lines[1][0].x + width / 2.0 - PAGE_WIDTH / 2.0).abs() < 0.05);
        assert_eq!(line_text(&lines[2]), "Plain end");
        assert!((lines[2][0].x - MARGIN_LEFT).abs() < 0.02);
        assert!(lines[0][0].y - lines[1][0].y > BODY_LEADING + 1.0);
        assert!(lines[1][0].y - lines[2][0].y > BODY_LEADING + 1.0);
    }

    #[test]
    fn long_mixed_style_words_wrap_by_character_inside_the_margin() {
        let bold_run = "B".repeat(80);
        let italic_run = "I".repeat(80);
        let underlined_run = "U".repeat(80);
        let body = format!("Vor [b]{bold_run}[/b][i]{italic_run}[/i][u]{underlined_run}[/u] Nach");
        let mut doc = Doc::new("Test");
        doc.chapter_body(&body, &[]);
        let draws = text_draws(&doc.ops);
        let lines = drawn_lines(draws.clone());
        assert!(lines.len() >= 4, "the long word must wrap over lines");
        for line in &lines {
            let width = line_width(line);
            assert!(
                width <= text_width() + 0.05,
                "line is {width} wide: {:?}",
                line_text(line)
            );
            assert!(line[0].x >= MARGIN_LEFT - 0.01);
            assert!(line[0].x + width <= PAGE_WIDTH - MARGIN_RIGHT + 0.05);
        }
        let joined: String = lines.iter().map(|line| line_text(line)).collect();
        let expected = format!("Vor{bold_run}{italic_run}{underlined_run}Nach");
        assert_eq!(joined.split_whitespace().collect::<String>(), expected);
        for draw in &draws {
            if draw.text.chars().all(|c| c == 'B') {
                assert_eq!(draw.face, "Bold");
            } else if draw.text.chars().all(|c| c == 'I') {
                assert_eq!(draw.face, "Italic");
            } else if draw.text.chars().all(|c| c == 'U') {
                assert_eq!(draw.face, "Roman");
            }
        }
        let marks = underlines(&doc.ops);
        assert!(
            marks.len() >= 2,
            "underline must continue across wrapped lines"
        );
        for (start, end, y) in marks {
            let marked: Vec<&TextDraw> = draws
                .iter()
                .filter(|draw| draw.text.chars().all(|c| c == 'U'))
                .collect();
            assert!(marked.iter().any(|draw| {
                (draw.y - 2.0 - y).abs() < 0.02
                    && (draw.x - start).abs() < 0.02
                    && (draw.x + measure(&draw.text, BODY_SIZE, Face::Roman) - end).abs() < 0.02
            }));
        }
    }
}
