//! File names, chapter text and the PDF/text export.

use super::*;

/// Where an export goes when the author has not picked a folder yet:
/// Documents\Fenstead, so the files are easy to find afterwards.
pub fn default_export_dir() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let documents = PathBuf::from(&profile).join("Documents");
        if documents.is_dir() {
            return documents.join("Fenstead");
        }
        return PathBuf::from(profile).join("Fenstead");
    }
    data_dir().join("exports")
}

/// A name that Windows accepts as a file name, keeping the author's spelling,
/// capitals and umlauts where it can.
pub fn file_name_part(text: &str, fallback: &str) -> String {
    let mut out = String::new();
    let mut space = false;
    for ch in text.trim().chars() {
        let bad =
            ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*');
        if bad || ch.is_whitespace() {
            space = !out.is_empty();
            continue;
        }
        if space {
            out.push(' ');
            space = false;
        }
        out.push(ch);
    }
    let mut out = out.trim_end_matches(['.', ' ']).to_string();
    // Windows counts file name components in UTF-16 code units, not scalar
    // values, so keep the limit in the unit the filesystem actually uses.
    if out.encode_utf16().count() > 70 {
        let mut limited = String::new();
        let mut units = 0usize;
        for ch in out.chars() {
            let next = ch.len_utf16();
            if units + next > 70 {
                break;
            }
            limited.push(ch);
            units += next;
        }
        out = limited.trim_end_matches(['.', ' ']).to_string();
    }
    if out.is_empty() || windows_reserved(&out) {
        fallback.to_string()
    } else {
        out
    }
}

/// Windows reserves these names even with an extension, so `CON.pdf` cannot be
/// written at all. A book with such a title exports under the fallback name.
fn windows_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").trim_end();
    let stem = stem.to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return true;
    }
    let chars: Vec<char> = stem.chars().collect();
    let device = chars.len() == 4
        && ((chars[0] == 'C' && chars[1] == 'O' && chars[2] == 'M')
            || (chars[0] == 'L' && chars[1] == 'P' && chars[2] == 'T'))
        && matches!(chars[3], '1'..='9' | '¹' | '²' | '³');
    device
}

/// A name the author typed, minus an extension of the same kind, so
/// "Draft.pdf" does not become "Draft.pdf.pdf".
pub(crate) fn without_extension<'a>(name: &'a str, extension: &str) -> &'a str {
    let trimmed = name.trim_end();
    let candidate = trimmed.trim_end_matches(['.', ' ']);
    let start = candidate.len().saturating_sub(extension.len());
    if candidate.len() >= extension.len()
        && candidate.is_char_boundary(start)
        && candidate[start..].eq_ignore_ascii_case(extension)
    {
        candidate[..start].trim_end()
    } else {
        trimmed
    }
}

pub fn pdf_file_name(name: &str) -> String {
    format!(
        "{}.pdf",
        file_name_part(without_extension(name, ".pdf"), "Story")
    )
}

pub fn docx_file_name(name: &str) -> String {
    format!(
        "{}.docx",
        file_name_part(without_extension(name, ".docx"), "Story")
    )
}

pub fn epub_file_name(name: &str) -> String {
    format!(
        "{}.epub",
        file_name_part(without_extension(name, ".epub"), "Story")
    )
}

pub fn chapter_file_name(name: &str, story: &Story, index: usize) -> String {
    let chapter = &story.chapters[index];
    let width = story.chapters.len().max(1).to_string().len().max(2);
    format!(
        "{}_{:0width$}_{}.txt",
        file_name_part(without_extension(name, ".txt"), "Story"),
        index + 1,
        file_name_part(&chapter.title, "Chapter"),
        width = width
    )
}

/// One chapter as a plain text file: which book it belongs to, which chapter
/// it is, then the prose. Windows line endings, so Notepad and Word both see
/// proper paragraphs.
pub fn chapter_text(story: &Story, index: usize) -> String {
    let chapter = &story.chapters[index];
    format!(
        "{}\r\nChapter {} of {} — {}\r\n\r\n{}\r\n",
        safe_text(&story.title, false),
        index + 1,
        story.chapters.len(),
        safe_text(&chapter.title, false),
        crlf(&crate::pdf::strip_format_tags(&safe_text(&chapter.body, true)))
    )
}

/// Drop control characters a text editor would render as garbage; line breaks
/// and tabs survive in prose, but a heading stays on one line.
fn safe_text(text: &str, keep_line_breaks: bool) -> String {
    let cleaned: String = text
        .chars()
        .map(|ch| {
            if ch.is_control() && !(keep_line_breaks && matches!(ch, '\n' | '\r' | '\t')) {
                ' '
            } else {
                ch
            }
        })
        .collect();
    if keep_line_breaks {
        cleaned.trim().to_string()
    } else {
        cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

pub(crate) fn crlf(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\r\n")
}

/// Where the PDF for `name` goes inside `dir`.
pub fn pdf_target(name: &str, dir: &Path) -> PathBuf {
    dir.join(pdf_file_name(name))
}

/// Where the DOCX for `name` goes inside `dir`.
pub fn docx_target(name: &str, dir: &Path) -> PathBuf {
    dir.join(docx_file_name(name))
}

/// Where the EPUB for `name` goes inside `dir`.
pub fn epub_target(name: &str, dir: &Path) -> PathBuf {
    dir.join(epub_file_name(name))
}

/// Where each chapter file for `name` goes inside `dir`.
pub fn chapter_targets(name: &str, story: &Story, dir: &Path) -> Vec<PathBuf> {
    (0..story.chapters.len())
        .map(|index| dir.join(chapter_file_name(name, story, index)))
        .collect()
}

/// The whole story as one PDF, written into `dir` under `name`.
pub fn export_pdf(story: &Story, name: &str, dir: &Path) -> Result<PathBuf, String> {
    export_pdf_with_cover(story, name, dir, None)
}

/// The whole story as one PDF, with an optional JPEG cover as the first page.
pub fn export_pdf_with_cover(
    story: &Story,
    name: &str,
    dir: &Path,
    cover: Option<&[u8]>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("Could not create the folder: {e}"))?;
    let path = pdf_target(name, dir);
    fs::write(&path, crate::pdf::story_pdf_with_cover(story, cover))
        .map_err(|e| format!("Could not write {}: {e}", path.display()))?;
    Ok(path)
}

/// The whole story as one Word document, written into `dir` under `name`.
pub fn export_docx(story: &Story, name: &str, dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("Could not create the folder: {e}"))?;
    let path = docx_target(name, dir);
    let mut zip = ZipWriter::new();
    for (part_name, bytes) in docx_parts(story) {
        zip.add(part_name, &bytes);
    }
    fs::write(&path, zip.finish())
        .map_err(|e| format!("Could not write {}: {e}", path.display()))?;
    Ok(path)
}

/// The whole story as one EPUB book, written into `dir` under `name`.
pub fn export_epub(story: &Story, name: &str, dir: &Path) -> Result<PathBuf, String> {
    export_epub_with_cover(story, name, dir, None)
}

/// The whole story as one EPUB book, with an optional JPEG cover as the first
/// page and the package's cover image.
pub fn export_epub_with_cover(
    story: &Story,
    name: &str,
    dir: &Path,
    cover: Option<&[u8]>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("Could not create the folder: {e}"))?;
    let path = epub_target(name, dir);
    let mut zip = ZipWriter::new();
    for (part_name, bytes) in epub_parts_with_cover(story, cover) {
        zip.add(part_name.as_str(), &bytes);
    }
    fs::write(&path, zip.finish())
        .map_err(|e| format!("Could not write {}: {e}", path.display()))?;
    Ok(path)
}

/// One text file per chapter, written into `dir` under `name`, as
/// `name_01_chapter title.txt`. The caller asks before replacing files.
pub fn export_chapters(story: &Story, name: &str, dir: &Path) -> Result<Vec<PathBuf>, String> {
    if story.chapters.is_empty() {
        return Err("This story has no chapters yet.".to_string());
    }
    fs::create_dir_all(dir).map_err(|e| format!("Could not create the folder: {e}"))?;
    let mut written = Vec::new();
    for (index, path) in chapter_targets(name, story, dir).into_iter().enumerate() {
        fs::write(&path, chapter_text(story, index))
            .map_err(|e| format!("Could not write {}: {e}", path.display()))?;
        written.push(path);
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_stay_inside_windows_utf16_limits() {
        let star = "😀".repeat(80);
        let part = file_name_part(&star, "Story");
        assert_eq!(part.encode_utf16().count(), 70);
        assert_eq!(part.chars().count(), 35);

        let mut story = Library::sample().stories[0].clone();
        story.title = star.clone();
        story.chapters[0].title = star;
        let file = chapter_file_name(&story.title, &story, 0);
        let name = file.strip_suffix(".txt").unwrap();
        assert!(
            name.encode_utf16().count() <= 251,
            "component too long: {} UTF-16 units",
            name.encode_utf16().count()
        );
    }

    #[test]
    fn superscript_device_names_are_reserved_too() {
        assert_eq!(file_name_part("COM¹", "Story"), "Story");
        assert_eq!(file_name_part("lpt³.txt", "Story"), "Story");
        assert_eq!(file_name_part("COM⁴", "Story"), "COM⁴");
        assert_eq!(file_name_part("CONIN$", "Story"), "Story");
        assert_eq!(file_name_part("conout$.pdf", "Story"), "Story");
    }

    #[test]
    fn a_name_that_is_only_an_extension_falls_back() {
        assert_eq!(pdf_file_name(".pdf"), "Story.pdf");
        assert_eq!(pdf_file_name(".PDF"), "Story.pdf");
        assert_eq!(pdf_file_name("Draft.pdf."), "Draft.pdf");
        assert_eq!(pdf_file_name("Draft.pdf ."), "Draft.pdf");
        assert_eq!(pdf_file_name("Draft..."), "Draft.pdf");
        assert_eq!(docx_file_name(".docx"), "Story.docx");
        assert_eq!(epub_file_name(".epub"), "Story.epub");
        let story = &Library::sample().stories[0];
        assert_eq!(
            chapter_file_name(".txt", story, 0),
            "Story_01_The Tide Map.txt"
        );
    }

    #[test]
    fn chapter_numbers_widen_past_ninety_nine() {
        let mut story = Library::sample().stories[0].clone();
        while story.chapters.len() < 100 {
            let mut chapter = story.chapters[0].clone();
            chapter.title = format!("Chapter {}", story.chapters.len() + 1);
            story.chapters.push(chapter);
        }
        assert_eq!(
            chapter_file_name("Book", &story, 0),
            "Book_001_The Tide Map.txt"
        );
        assert_eq!(
            chapter_file_name("Book", &story, 99),
            "Book_100_Chapter 100.txt"
        );
    }

    #[test]
    fn crlf_normalises_every_kind_of_line_break() {
        assert_eq!(crlf("a\rb\r\nc\nd"), "a\r\nb\r\nc\r\nd");
        assert_eq!(crlf("no break"), "no break");
    }

    #[test]
    fn chapter_text_keeps_control_characters_out_of_notepad() {
        let mut story = Library::sample().stories[0].clone();
        story.title = "Book\u{0007}\nTitle".to_string();
        story.chapters[0].title = "Chap\u{000C}ter".to_string();
        story.chapters[0].body = "line1\rline2\u{0007}\nline3".to_string();
        let text = chapter_text(&story, 0);
        assert!(
            text.starts_with(
                "Book Title\r\nChapter 1 of 3 — Chap ter\r\n\r\nline1\r\nline2 \r\nline3\r\n"
            ),
            "{text:?}"
        );
        for bad in ['\u{0007}', '\u{000C}'] {
            assert!(!text.contains(bad));
        }
    }

    fn txt_temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fenstead-txt-{tag}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp folder");
        dir
    }

    #[test]
    fn chapter_text_strips_wrapping_bbcode_and_keeps_everything_else() {
        let mut story = Library::sample().stories[0].clone();
        story.title = "Book".to_string();
        story.chapters[0].title = "Opening".to_string();
        story.chapters[0].body = concat!(
            "Vor dem Block  \n",
            "\n",
            "[center][b]My little Pony[/b][/center]\n",
            "[center][i]Inquisition[/i][/center]\n",
            "\n",
            "Grüße & Küsse — „Zitat“ 😀\n",
            "  eingerückt\tmit Tab\n",
            "letzte Zeile"
        )
        .to_string();
        let text = chapter_text(&story, 0);
        let chapter_count = story.chapters.len();
        assert_eq!(
            text,
            format!(
                "Book\r\nChapter 1 of {chapter_count} — Opening\r\n\r\n{}\r\n",
                concat!(
                    "Vor dem Block  \r\n",
                    "\r\n",
                    "My little Pony\r\n",
                    "Inquisition\r\n",
                    "\r\n",
                    "Grüße & Küsse — „Zitat“ 😀\r\n",
                    "  eingerückt\tmit Tab\r\n",
                    "letzte Zeile"
                )
            ),
            "{text:?}"
        );
        for code in ["[center]", "[/center]", "[b]", "[/b]", "[i]", "[/i]"] {
            assert!(!text.contains(code), "{code} leaked: {text:?}");
        }
        assert!(!text.replace("\r\n", "").contains('\n'), "bare LF: {text:?}");
    }

    #[test]
    fn chapter_text_removes_inline_and_nested_tags_but_keeps_unknown_brackets() {
        let mut story = Library::sample().stories[0].clone();
        story.title = "Book".to_string();
        story.chapters[0].title = "Opening".to_string();
        story.chapters[0].body = concat!(
            "Ein [i]dinokm[/i], [i]drem[/i] and [i]lok[/i] Satz.\n",
            "[b][i]fett und kursiv[/i][/b] und [u]unterstrichen[/u]\n",
            "[I]GROSS[/I] [CENTER][B]Mix[/B][/CENTER] [i]a[/i][i]b[/i]\n",
            "[note]bleibt[/note] und [note] auch\n",
            "Unfertig [b offen und [i]ohne Ende\n",
            "  [i]eingerückt[/i]\tTab  \n",
            "Ende [i]grün[/i]"
        )
        .to_string();
        let text = chapter_text(&story, 0);
        assert_eq!(
            text,
            format!(
                "Book\r\nChapter 1 of {} — Opening\r\n\r\n{}\r\n",
                story.chapters.len(),
                concat!(
                    "Ein dinokm, drem and lok Satz.\r\n",
                    "fett und kursiv und unterstrichen\r\n",
                    "GROSS Mix ab\r\n",
                    "[note]bleibt[/note] und [note] auch\r\n",
                    "Unfertig [b offen und ohne Ende\r\n",
                    "  eingerückt\tTab  \r\n",
                    "Ende grün"
                )
            ),
            "{text:?}"
        );
    }

    #[test]
    fn inline_tags_are_removed_across_mixed_line_endings() {
        let mut story = Library::sample().stories[0].clone();
        story.title = "Book".to_string();
        story.chapters[0].title = "Opening".to_string();
        story.chapters[0].body =
            "[i]eins[/i]\r\n\r[I]zwei[/I]\n[b]drei[/b]\r\n\r\n  [u]vier[/u]\t\rfünf"
                .to_string();
        let text = chapter_text(&story, 0);
        assert_eq!(
            text,
            format!(
                "Book\r\nChapter 1 of {} — Opening\r\n\r\neins\r\n\r\nzwei\r\ndrei\r\n\r\n  vier\t\r\nfünf\r\n",
                story.chapters.len()
            ),
            "{text:?}"
        );
        assert!(!text.replace("\r\n", "").contains('\n'));
        assert!(!text.replace("\r\n", "").contains('\r'));
    }

    #[test]
    fn txt_file_export_writes_the_dinokm_example_plain() {
        let mut story = Library::sample().stories[0].clone();
        story.title = "Book".to_string();
        story.chapters[0].title = "Opening".to_string();
        story.chapters[0].body = concat!(
            "[i]dinokm[/i], [i]drem[/i] and [i]lok[/i]\n",
            "Ein [i]dinokm[/i], [i]drem[/i] and [i]lok[/i] Satz."
        )
        .to_string();
        let dir = txt_temp_dir("dinokm");
        let files = export_chapters(&story, "Book", &dir).expect("txt export");
        assert_eq!(files.len(), story.chapters.len());
        let text = fs::read_to_string(&files[0]).expect("read txt");
        assert!(
            text.ends_with("dinokm, drem and lok\r\nEin dinokm, drem and lok Satz.\r\n"),
            "{text:?}"
        );
        assert!(!text.contains('['), "{text:?}");
        assert!(!text.replace("\r\n", "").contains('\n'), "{text:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn chapter_text_handles_crlf_around_formatting_lines() {
        let mut story = Library::sample().stories[0].clone();
        story.title = "Book".to_string();
        story.chapters[0].title = "Opening".to_string();
        story.chapters[0].body = concat!(
            "eins\r\n\r\n",
            "[center][b]My little Pony[/b][/center]\r\n",
            "[center][i]Inquisition[/i][/center]\r\n",
            "\r\nzwei\r[b]drei[/b]\nvier"
        )
        .to_string();
        let text = chapter_text(&story, 0);
        assert_eq!(
            text,
            format!(
                "Book\r\nChapter 1 of {} — Opening\r\n\r\neins\r\n\r\nMy little Pony\r\nInquisition\r\n\r\nzwei\r\ndrei\r\nvier\r\n",
                story.chapters.len()
            ),
            "{text:?}"
        );
        assert!(!text.replace("\r\n", "").contains('\n'));
        assert!(!text.replace("\r\n", "").contains('\r'));
    }

    #[test]
    fn txt_export_writes_more_than_a_hundred_chapters_and_refreshes_files() {
        let mut story = Library::sample().stories[0].clone();
        story.title = "Grüße & Küsse".to_string();
        let template = story.chapters[0].clone();
        story.chapters.clear();
        for number in 1..=105 {
            let mut chapter = template.clone();
            chapter.title = format!("Kapitel {number}: Süd/Titel?");
            chapter.body = format!(
                "Zeile eins  \n\n[center][b]My little Pony[/b][/center]\n[center][i]Inquisition[/i][/center]\nEin [I]Wort {number}[/I] bleibt [note].\n\nGrüße 😀 {number}"
            );
            story.chapters.push(chapter);
        }
        let dir = txt_temp_dir("hundred");
        let name = "Grüße & Küsse";
        let files = export_chapters(&story, name, &dir).expect("txt export");
        assert_eq!(files.len(), 105);
        assert_eq!(
            files[0].file_name().unwrap().to_string_lossy(),
            "Grüße & Küsse_001_Kapitel 1 Süd Titel.txt"
        );
        assert_eq!(
            files[104].file_name().unwrap().to_string_lossy(),
            "Grüße & Küsse_105_Kapitel 105 Süd Titel.txt"
        );
        for (index, path) in files.iter().enumerate() {
            assert!(path.is_file(), "missing {}", path.display());
            let bytes = fs::read(path).expect("read txt");
            let text = String::from_utf8(bytes).expect("utf8");
            assert!(
                text.starts_with(&format!(
                    "Grüße & Küsse\r\nChapter {} of 105 — Kapitel {}: Süd/Titel?\r\n\r\n",
                    index + 1,
                    index + 1
                )),
                "{text:?}"
            );
            assert!(
                text.contains(&format!(
                    "Zeile eins  \r\n\r\nMy little Pony\r\nInquisition\r\nEin Wort {} bleibt [note].\r\n\r\nGrüße 😀 {}\r\n",
                    index + 1,
                    index + 1
                )),
                "{text:?}"
            );
            assert!(!text.contains("[center]"), "{text:?}");
            assert!(!text.contains("[/"), "{text:?}");
            assert!(!text.to_ascii_lowercase().contains("[i]"), "{text:?}");
            assert!(text.contains("[note]"), "{text:?}");
            assert!(!text.replace("\r\n", "").contains('\n'), "bare LF: {text:?}");
            assert!(!text.replace("\r\n", "").contains('\r'), "bare CR: {text:?}");
        }

        // An existing file is replaced, and a deleted one is written again.
        fs::write(&files[0], "alter Inhalt").expect("plant old text");
        fs::remove_file(&files[50]).expect("delete one file");
        assert!(!files[50].exists());

        let again = export_chapters(&story, name, &dir).expect("second txt export");
        assert_eq!(again, files);
        assert_eq!(
            fs::read_to_string(&files[0]).expect("read replaced"),
            chapter_text(&story, 0)
        );
        assert_eq!(
            fs::read(&files[50]).expect("recreated file"),
            chapter_text(&story, 50).as_bytes()
        );
        assert_eq!(
            fs::read(&files[104]).expect("last file"),
            chapter_text(&story, 104).as_bytes()
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
