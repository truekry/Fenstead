//! EPUB package parts: turns a `Story` into the XHTML/OPF/NCX parts that make
//! up an `.epub` file. No ZIP writing here — the caller packages the parts.

use super::*;
use std::fmt::Write as _;

#[cfg(test)]
pub(crate) fn epub_parts(story: &Story) -> Vec<(String, Vec<u8>)> {
    epub_parts_with_cover(story, None)
}

pub(crate) fn epub_parts_with_cover(story: &Story, cover: Option<&[u8]>) -> Vec<(String, Vec<u8>)> {
    let has_cover = cover.is_some();
    let mut parts: Vec<(String, Vec<u8>)> = Vec::new();

    // mimetype must be first.
    parts.push(("mimetype".to_string(), b"application/epub+zip".to_vec()));

    parts.push((
        "META-INF/container.xml".to_string(),
        container_xml().into_bytes(),
    ));

    let high = content_hash(&story.key);
    let low = content_hash(&story.title);
    let identifier = format!(
        "urn:uuid:{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (high >> 32) as u32,
        (high >> 16) as u16,
        high as u16,
        (low >> 48) as u16,
        low & 0x0000_ffff_ffff_ffffu64
    );

    parts.push((
        "OEBPS/content.opf".to_string(),
        content_opf(story, &identifier, has_cover).into_bytes(),
    ));
    parts.push((
        "OEBPS/nav.xhtml".to_string(),
        nav_xhtml(story, has_cover).into_bytes(),
    ));
    parts.push((
        "OEBPS/toc.ncx".to_string(),
        toc_ncx(story, &identifier, has_cover).into_bytes(),
    ));
    parts.push(("OEBPS/styles.css".to_string(), styles_css().into_bytes()));
    parts.push((
        "OEBPS/title.xhtml".to_string(),
        title_xhtml(story).into_bytes(),
    ));
    if let Some(cover) = cover {
        parts.push(("OEBPS/cover.jpg".to_string(), cover.to_vec()));
        parts.push((
            "OEBPS/cover.xhtml".to_string(),
            cover_xhtml(story).into_bytes(),
        ));
    }

    for (i, chapter) in story.chapters.iter().enumerate() {
        let name = format!("OEBPS/chapter-{:03}.xhtml", i + 1);
        parts.push((name, chapter_xhtml(chapter).into_bytes()));
    }

    parts
}

fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn xml_decl() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>"#
}

fn container_xml() -> String {
    format!(
        "{}\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n\
         <rootfiles>\n\
         <rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/>\n\
         </rootfiles>\n\
         </container>",
        xml_decl()
    )
}

fn content_opf(story: &Story, identifier: &str, has_cover: bool) -> String {
    let mut s = String::new();
    let _ = write!(s, "{}", xml_decl());
    s.push('\n');
    s.push_str(
        "<package xmlns=\"http://www.idpf.org/2007/opf\" unique-identifier=\"bookid\" version=\"3.0\">\n",
    );
    s.push_str(
        "  <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\">\n",
    );
    let _ = writeln!(s, "    <dc:title>{}</dc:title>", esc(&story.title));
    s.push_str("    <dc:language>und</dc:language>\n");
    let _ = writeln!(
        s,
        "    <dc:identifier id=\"bookid\">{}</dc:identifier>",
        esc(identifier)
    );
    s.push_str("    <meta property=\"dcterms:modified\">2026-12-01T00:00:00Z</meta>\n");
    if has_cover {
        s.push_str("    <meta name=\"cover\" content=\"cover-image\"/>\n");
    }
    s.push_str("  </metadata>\n");

    s.push_str("  <manifest>\n");
    s.push_str("    <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n");
    s.push_str("    <item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\n");
    s.push_str("    <item id=\"css\" href=\"styles.css\" media-type=\"text/css\"/>\n");
    if has_cover {
        s.push_str("    <item id=\"cover-image\" href=\"cover.jpg\" media-type=\"image/jpeg\" properties=\"cover-image\"/>\n");
        s.push_str(
            "    <item id=\"cover\" href=\"cover.xhtml\" media-type=\"application/xhtml+xml\"/>\n",
        );
    }
    s.push_str(
        "    <item id=\"title\" href=\"title.xhtml\" media-type=\"application/xhtml+xml\"/>\n",
    );
    for (i, _ch) in story.chapters.iter().enumerate() {
        let _ = writeln!(
            s,
            "    <item id=\"chapter-{:03}\" href=\"chapter-{:03}.xhtml\" media-type=\"application/xhtml+xml\"/>",
            i + 1,
            i + 1
        );
    }
    s.push_str("  </manifest>\n");

    s.push_str("  <spine toc=\"ncx\">\n");
    if has_cover {
        s.push_str("    <itemref idref=\"cover\"/>\n");
    }
    s.push_str("    <itemref idref=\"title\"/>\n");
    s.push_str("    <itemref idref=\"nav\"/>\n");
    for i in 0..story.chapters.len() {
        let _ = writeln!(s, "    <itemref idref=\"chapter-{:03}\"/>", i + 1);
    }
    s.push_str("  </spine>\n");
    if has_cover {
        s.push_str("  <guide>\n    <reference type=\"cover\" title=\"Cover\" href=\"cover.xhtml\"/>\n  </guide>\n");
    }
    s.push_str("</package>\n");
    s
}

fn nav_xhtml(story: &Story, has_cover: bool) -> String {
    let mut s = String::new();
    let _ = write!(s, "{}", xml_decl());
    s.push('\n');
    s.push_str(
        "<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">\n",
    );
    s.push_str("<head>\n");
    let _ = writeln!(s, "  <title>{}</title>", esc(&story.title));
    s.push_str("  <link rel=\"stylesheet\" type=\"text/css\" href=\"styles.css\"/>\n");
    s.push_str("</head>\n<body>\n");
    s.push_str("<nav epub:type=\"toc\" id=\"toc\"><ol>");
    if has_cover {
        s.push_str("<li><a href=\"cover.xhtml\">Cover</a></li>");
    }
    if !story.chapters.is_empty() {
        // Front matter first, so the title page and the contents are not
        // listed as part of chapter one.
        s.push_str("<li><a href=\"title.xhtml\">Title Page</a></li>");
        s.push_str("<li><a href=\"nav.xhtml\">Contents</a></li>");
    }
    for (i, ch) in story.chapters.iter().enumerate() {
        let _ = write!(
            s,
            "<li><a href=\"chapter-{:03}.xhtml\">{}. {}</a></li>",
            i + 1,
            i + 1,
            esc(&ch.title)
        );
    }
    s.push_str("</ol></nav>\n");
    s.push_str("</body>\n</html>\n");
    s
}

fn toc_ncx(story: &Story, identifier: &str, has_cover: bool) -> String {
    let mut s = String::new();
    let _ = write!(s, "{}", xml_decl());
    s.push('\n');
    s.push_str("<ncx xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\">\n");
    s.push_str("  <head>\n");
    let _ = writeln!(
        s,
        "    <meta name=\"dtb:uid\" content=\"{}\"/>",
        esc(identifier)
    );
    s.push_str("    <meta name=\"dtb:depth\" content=\"1\"/>\n");
    s.push_str("    <meta name=\"dtb:totalPageCount\" content=\"0\"/>\n");
    s.push_str("    <meta name=\"dtb:maxPageNumber\" content=\"0\"/>\n");
    s.push_str("  </head>\n");
    let _ = writeln!(
        s,
        "  <docTitle><text>{}</text></docTitle>",
        esc(&story.title)
    );
    s.push_str("  <navMap>\n");
    let mut play_order = 1;
    if has_cover {
        let _ = writeln!(
            s,
            "    <navPoint id=\"navPoint-cover\" playOrder=\"{play_order}\">\n\
             <navLabel><text>Cover</text></navLabel>\n\
             <content src=\"cover.xhtml\"/>\n\
             </navPoint>"
        );
        play_order += 1;
    }
    if !story.chapters.is_empty() {
        let _ = writeln!(
            s,
            "    <navPoint id=\"navPoint-title\" playOrder=\"{play_order}\">\n\
             <navLabel><text>Title Page</text></navLabel>\n\
             <content src=\"title.xhtml\"/>\n\
             </navPoint>\n\
             <navPoint id=\"navPoint-contents\" playOrder=\"{}\">\n\
             <navLabel><text>Contents</text></navLabel>\n\
             <content src=\"nav.xhtml\"/>\n\
             </navPoint>",
            play_order + 1
        );
        play_order += 2;
    }
    for (i, ch) in story.chapters.iter().enumerate() {
        let order = play_order;
        play_order += 1;
        let _ = writeln!(
            s,
            "    <navPoint id=\"navPoint-{}\" playOrder=\"{}\">\n\
             <navLabel><text>{}. {}</text></navLabel>\n\
             <content src=\"chapter-{:03}.xhtml\"/>\n\
             </navPoint>",
            i + 1,
            order,
            i + 1,
            esc(&ch.title),
            i + 1
        );
    }
    s.push_str("  </navMap>\n");
    s.push_str("</ncx>\n");
    s
}

fn styles_css() -> String {
    "body { font-family: serif; line-height: 1.5; margin: 1em; }\n\
     h1 { font-size: 1.6em; margin: 1em 0 0.5em; }\n\
     p { margin: 0 0 0.8em; text-indent: 1em; }\n\
     strong { font-weight: bold; }\n\
     em { font-style: italic; }\n\
     u { text-decoration: underline; }\n\
     body.cover { margin: 0; padding: 0; text-align: center; }\n\
     body.cover img { max-width: 100%; max-height: 100%; }\n"
        .to_string()
}

fn cover_xhtml(story: &Story) -> String {
    let mut s = String::new();
    let _ = write!(s, "{}", xml_decl());
    s.push('\n');
    s.push_str("<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\">\n");
    s.push_str("<head>\n");
    let _ = writeln!(s, "  <title>Cover — {}</title>", esc(&story.title));
    s.push_str("  <link rel=\"stylesheet\" type=\"text/css\" href=\"styles.css\"/>\n");
    s.push_str("</head>\n<body class=\"cover\">\n");
    let _ = writeln!(
        s,
        "  <img src=\"cover.jpg\" alt=\"Cover of {}\"/>",
        esc(&story.title)
    );
    s.push_str("</body>\n</html>\n");
    s
}

fn title_xhtml(story: &Story) -> String {
    let mut s = String::new();
    let _ = write!(s, "{}", xml_decl());
    s.push('\n');
    s.push_str("<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\">\n");
    s.push_str("<head>\n");
    let _ = writeln!(s, "  <title>{}</title>", esc(&story.title));
    s.push_str("  <link rel=\"stylesheet\" type=\"text/css\" href=\"styles.css\"/>\n");
    s.push_str("</head>\n<body>\n");
    let _ = writeln!(s, "<h1>{}</h1>", esc(&story.title));
    if !story.premise.trim().is_empty() {
        let _ = writeln!(s, "<p>{}</p>", esc(story.premise.trim()));
    }
    s.push_str("</body>\n</html>\n");
    s
}

fn chapter_xhtml(chapter: &Chapter) -> String {
    let mut s = String::new();
    let _ = write!(s, "{}", xml_decl());
    s.push('\n');
    s.push_str("<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\">\n");
    s.push_str("<head>\n");
    let _ = writeln!(s, "  <title>{}</title>", esc(&chapter.title));
    s.push_str("  <link rel=\"stylesheet\" type=\"text/css\" href=\"styles.css\"/>\n");
    s.push_str("</head>\n<body>\n");
    let _ = writeln!(s, "<h1>{}</h1>", esc(&chapter.title));

    let chars: Vec<char> = chapter.body.chars().collect();
    let ranges = crate::pdf::paragraph_ranges(&chapter.body);
    for r in ranges {
        let start = r.start;
        let end = r.end;
        // Filter format runs into this paragraph's local coordinate space.
        let mut local: Vec<FormatRun> = Vec::new();
        for fr in &chapter.formats {
            let ls = fr.start.max(start).min(end);
            let le = fr.end.max(start).min(end);
            if ls < le {
                local.push(FormatRun {
                    start: ls - start,
                    end: le - start,
                    format: fr.format,
                });
            }
        }
        let segs = run_segments(&local, end - start);
        s.push_str("<p>");
        for (range, fmt) in segs {
            let seg_text: String = chars[start + range.start..start + range.end]
                .iter()
                .collect();
            let mut text = esc(&seg_text);
            if fmt.underline {
                text = format!("<u>{}</u>", text);
            }
            if fmt.italic {
                text = format!("<em>{}</em>", text);
            }
            if fmt.bold {
                text = format!("<strong>{}</strong>", text);
            }
            s.push_str(&text);
        }
        s.push_str("</p>\n");
    }

    s.push_str("</body>\n</html>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mimetype_is_first_and_exact() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = epub_parts(&story);
        assert_eq!(parts[0].0, "mimetype");
        assert_eq!(parts[0].1, b"application/epub+zip");
    }

    #[test]
    fn epub_parts_have_container_opf_nav_ncx_and_chapters() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = epub_parts(&story);
        let names: Vec<&str> = parts.iter().map(|(n, _)| n.as_str()).collect();
        for required in [
            "mimetype",
            "META-INF/container.xml",
            "OEBPS/content.opf",
            "OEBPS/nav.xhtml",
            "OEBPS/toc.ncx",
            "OEBPS/styles.css",
            "OEBPS/title.xhtml",
            "OEBPS/chapter-001.xhtml",
        ] {
            assert!(names.contains(&required), "missing {required}");
        }
    }

    #[test]
    fn nav_and_ncx_have_one_entry_per_chapter() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = epub_parts(&story);
        let nav = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| n == "OEBPS/nav.xhtml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        let ncx = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| n == "OEBPS/toc.ncx")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        let chapter_count = story.chapters.len();
        // Title page and contents come first, then one entry per chapter.
        assert_eq!(nav.matches("<li>").count(), chapter_count + 2);
        assert_eq!(ncx.matches("<navPoint").count(), chapter_count + 2);
        assert!(nav.contains("<a href=\"title.xhtml\">Title Page</a>"));
        assert!(nav.contains("<a href=\"nav.xhtml\">Contents</a>"));
        assert!(ncx.contains("<text>Title Page</text>"));
        assert!(ncx.contains("<text>Contents</text>"));
        for (i, ch) in story.chapters.iter().enumerate() {
            assert!(nav.contains(&format!("{}. {}", i + 1, ch.title)));
            assert!(ncx.contains(&format!("{}. {}", i + 1, ch.title)));
        }
    }

    #[test]
    fn chapter_xhtml_has_heading_and_formatted_runs() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        let ch = &mut story.chapters[0];
        ch.body = "Mira".to_string();
        ch.formats = vec![crate::model::FormatRun {
            start: 0,
            end: 4,
            format: crate::model::RunFormat {
                bold: true,
                italic: true,
                underline: true,
            },
        }];
        let parts = epub_parts(&story);
        let doc = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| n == "OEBPS/chapter-001.xhtml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(doc.contains("<h1>"));
        assert!(doc.contains("</h1>"));
        assert!(doc.contains("<strong>"));
        assert!(doc.contains("<em>"));
        assert!(doc.contains("<u>"));
        assert!(doc.contains("Mira"));
    }

    #[test]
    fn xml_text_is_escaped() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.title = r#"A & B <C> "D" 'E'"#.to_string();
        story.chapters.clear();
        let parts = epub_parts(&story);
        let title_part = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| n == "OEBPS/title.xhtml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(title_part.contains("A &amp; B &lt;C&gt; &quot;D&quot; &apos;E&apos;"));
    }

    #[test]
    fn a_cover_is_the_first_spine_item_and_has_its_own_page() {
        let story = crate::model::Library::sample().stories[0].clone();
        let jpeg = b"\xFF\xD8\xFF\xD9";
        let parts = epub_parts_with_cover(&story, Some(jpeg));
        let names: Vec<&str> = parts.iter().map(|(name, _)| name.as_str()).collect();
        assert!(names.contains(&"OEBPS/cover.jpg"));
        assert!(names.contains(&"OEBPS/cover.xhtml"));

        let cover = parts
            .iter()
            .find(|(name, _)| name == "OEBPS/cover.jpg")
            .unwrap();
        assert_eq!(cover.1, jpeg);

        let opf = String::from_utf8(
            parts
                .iter()
                .find(|(name, _)| name == "OEBPS/content.opf")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(opf.contains("properties=\"cover-image\""));
        assert!(opf.contains("<itemref idref=\"cover\"/>"));
        assert!(opf.find("idref=\"cover\"").unwrap() < opf.find("idref=\"title\"").unwrap());

        let nav = String::from_utf8(
            parts
                .iter()
                .find(|(name, _)| name == "OEBPS/nav.xhtml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(nav.contains("<a href=\"cover.xhtml\">Cover</a>"));

        let ncx = String::from_utf8(
            parts
                .iter()
                .find(|(name, _)| name == "OEBPS/toc.ncx")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(ncx.contains("<text>Cover</text>"));
    }

    #[test]
    fn dc_identifier_is_canonical_uuid() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = epub_parts(&story);
        let opf = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| n == "OEBPS/content.opf")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        let idx = opf.find("urn:uuid:").unwrap();
        let uuid = &opf[idx..idx + 45];
        assert_eq!(uuid.len(), 45);
        let hex = &uuid["urn:uuid:".len()..];
        let groups: Vec<&str> = hex.split('-').collect();
        assert_eq!(groups.len(), 5);
        assert_eq!(groups[0].len(), 8);
        assert_eq!(groups[1].len(), 4);
        assert_eq!(groups[2].len(), 4);
        assert_eq!(groups[3].len(), 4);
        assert_eq!(groups[4].len(), 12);
        for group in groups {
            assert!(group.chars().all(|c| c.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn a_story_without_chapters_still_has_title_and_empty_toc() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.chapters.clear();
        let parts = epub_parts(&story);
        let names: Vec<&str> = parts.iter().map(|(n, _)| n.as_str()).collect();
        assert!(names.contains(&"OEBPS/title.xhtml"));
        let nav = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| n == "OEBPS/nav.xhtml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(nav.contains("<nav epub:type=\"toc\" id=\"toc\">"));
        assert!(!nav.contains("<li>"));
    }
}
