//! EPUB package parts: turns a `Story` into the XHTML/OPF/NCX parts that make
//! up an `.epub` file. No ZIP writing here — the caller packages the parts.

use super::*;
use std::fmt::Write as _;

#[cfg(test)]
pub(crate) fn epub_parts(story: &Story) -> Vec<(String, Vec<u8>)> {
    epub_parts_with_cover(story, None)
}

pub(crate) fn epub_parts_with_cover(story: &Story, cover: Option<&[u8]>) -> Vec<(String, Vec<u8>)> {
    let cover = cover.filter(|bytes| !bytes.is_empty());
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
            // XML 1.0 forbids most control characters; a literal line break
            // is collapsed to a space just as a browser would render it.
            '\t' | '\n' | '\r' => out.push(' '),
            '\u{0000}'..='\u{001F}' | '\u{FFFE}' | '\u{FFFF}' => out.push(' '),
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
     p.center { text-align: center; text-indent: 0; }\n\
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

    for paragraph in crate::pdf::rich_paragraphs(&chapter.body, &chapter.formats) {
        if paragraph.centered {
            s.push_str("<p class=\"center\">");
        } else {
            s.push_str("<p>");
        }
        for span in paragraph.spans {
            let mut text = esc(&span.text);
            if span.format.underline {
                text = format!("<u>{}</u>", text);
            }
            if span.format.italic {
                text = format!("<em>{}</em>", text);
            }
            if span.format.bold {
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
    use std::fs;
    use std::path::PathBuf;

    fn sample_story() -> Story {
        crate::model::Library::sample().stories[0].clone()
    }

    fn part(parts: &[(String, Vec<u8>)], name: &str) -> String {
        let bytes = part_bytes(parts, name);
        String::from_utf8(bytes.to_vec()).unwrap_or_else(|_| panic!("{name} is not UTF-8"))
    }

    fn part_bytes<'a>(parts: &'a [(String, Vec<u8>)], name: &str) -> &'a [u8] {
        parts
            .iter()
            .find(|(part_name, _)| part_name == name)
            .unwrap_or_else(|| panic!("missing part {name}"))
            .1
            .as_slice()
    }

    fn attr<'a>(text: &'a str, prefix: &str) -> &'a str {
        let start = text
            .find(prefix)
            .unwrap_or_else(|| panic!("missing {prefix} in {text}"))
            + prefix.len();
        let end = start
            + text[start..]
                .find('"')
                .unwrap_or_else(|| panic!("unterminated {prefix} in {text}"));
        &text[start..end]
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fenstead-epub-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn le16(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
    }

    fn le32(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &byte in data {
            crc ^= byte as u32;
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        crc ^ 0xFFFF_FFFF
    }

    /// Read the stored entries back out of an exported EPUB and verify the ZIP
    /// headers, checksums, central directory, and end-of-directory record.
    fn read_stored_zip(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
        let mut entries = Vec::new();
        let mut locals = Vec::new();
        let mut pos = 0usize;
        while pos + 4 <= bytes.len() && le32(bytes, pos) == 0x0403_4b50 {
            let flags = le16(bytes, pos + 6);
            let method = le16(bytes, pos + 8);
            let crc = le32(bytes, pos + 14);
            let packed = le32(bytes, pos + 18) as usize;
            let unpacked = le32(bytes, pos + 22) as usize;
            let name_len = le16(bytes, pos + 26) as usize;
            let extra_len = le16(bytes, pos + 28) as usize;
            assert_eq!(method, 0, "entries must be stored");
            assert_eq!(flags & 0x0008, 0, "no data descriptor expected");
            let name_start = pos + 30;
            let name = std::str::from_utf8(&bytes[name_start..name_start + name_len])
                .expect("entry name UTF-8")
                .to_string();
            let data_start = name_start + name_len + extra_len;
            assert!(data_start + unpacked <= bytes.len(), "{name}: truncated data");
            let data = bytes[data_start..data_start + unpacked].to_vec();
            assert_eq!(packed, unpacked, "{name}: stored sizes");
            assert_eq!(crc32(&data), crc, "{name}: CRC");
            locals.push((pos, name.clone()));
            entries.push((name, data));
            pos = data_start + packed;
        }
        let central_start = pos;
        assert!(
            pos + 4 <= bytes.len() && le32(bytes, pos) == 0x0201_4b50,
            "central directory missing"
        );
        let mut central = Vec::new();
        while pos + 4 <= bytes.len() && le32(bytes, pos) == 0x0201_4b50 {
            let crc = le32(bytes, pos + 16);
            let packed = le32(bytes, pos + 20) as usize;
            let unpacked = le32(bytes, pos + 24) as usize;
            let name_len = le16(bytes, pos + 28) as usize;
            let extra_len = le16(bytes, pos + 30) as usize;
            let comment_len = le16(bytes, pos + 32) as usize;
            let local_offset = le32(bytes, pos + 42) as usize;
            let name = std::str::from_utf8(&bytes[pos + 46..pos + 46 + name_len])
                .expect("central name UTF-8")
                .to_string();
            assert_eq!(le32(bytes, local_offset), 0x0403_4b50);
            assert_eq!(le32(bytes, local_offset + 14), crc);
            assert_eq!(le32(bytes, local_offset + 18) as usize, packed);
            assert_eq!(le32(bytes, local_offset + 22) as usize, unpacked);
            let local_name_len = le16(bytes, local_offset + 26) as usize;
            let local_name =
                std::str::from_utf8(&bytes[local_offset + 30..local_offset + 30 + local_name_len])
                    .unwrap();
            assert_eq!(local_name, name);
            central.push((name, local_offset));
            pos += 46 + name_len + extra_len + comment_len;
        }
        assert_eq!(central.len(), entries.len(), "central entry count");
        for ((name, _), (central_name, offset)) in entries.iter().zip(&central) {
            assert_eq!(name, central_name);
            assert!(locals.iter().any(|(at, local_name)| {
                *at == *offset && local_name == name
            }));
        }
        let eocd = pos;
        assert!(eocd + 22 <= bytes.len(), "EOCD missing");
        assert_eq!(le32(bytes, eocd), 0x0605_4b50);
        assert_eq!(le16(bytes, eocd + 8) as usize, entries.len());
        assert_eq!(le16(bytes, eocd + 10) as usize, entries.len());
        assert_eq!(le32(bytes, eocd + 12) as usize, eocd - central_start);
        assert_eq!(le32(bytes, eocd + 16) as usize, central_start);
        assert_eq!(eocd + 22, bytes.len(), "trailing bytes after EOCD");
        entries
    }

    fn check_entities(part_name: &str, text: &str) {
        let mut rest = text;
        while let Some(at) = rest.find('&') {
            let after = &rest[at + 1..];
            let end = after
                .find(';')
                .unwrap_or_else(|| panic!("{part_name}: unterminated entity"));
            let entity = &after[..end];
            assert!(
                matches!(entity, "amp" | "lt" | "gt" | "quot" | "apos"),
                "{part_name}: unexpected entity &{entity};"
            );
            rest = &after[end + 1..];
        }
    }

    fn is_xml_name_char(ch: char) -> bool {
        ch.is_ascii_alphanumeric() || matches!(ch, '_' | ':' | '-' | '.')
    }

    fn check_attributes(part_name: &str, mut attrs: &str) {
        attrs = attrs.trim();
        while !attrs.is_empty() {
            let eq = attrs
                .find('=')
                .unwrap_or_else(|| panic!("{part_name}: attribute without =: {attrs}"));
            let name = attrs[..eq].trim();
            assert!(
                !name.is_empty() && name.chars().all(is_xml_name_char),
                "{part_name}: bad attribute name {name:?}"
            );
            attrs = attrs[eq + 1..].trim_start();
            let quote = attrs
                .chars()
                .next()
                .unwrap_or_else(|| panic!("{part_name}: missing attribute value for {name}"));
            assert!(
                quote == '"' || quote == '\'',
                "{part_name}: unquoted attribute {name}"
            );
            let after = &attrs[1..];
            let end = after
                .find(quote)
                .unwrap_or_else(|| panic!("{part_name}: unterminated attribute {name}"));
            let value = &after[..end];
            assert!(
                !value.contains('<'),
                "{part_name}: raw < in attribute {name}"
            );
            check_entities(part_name, value);
            attrs = after[end + 1..].trim_start();
        }
    }

    /// Independent well-formedness check: declarations, tag nesting, quoted
    /// attributes, one root element, and only the five XML entities we emit.
    fn assert_well_formed_xml(part_name: &str, text: &str) {
        let declaration = r#"<?xml version="1.0" encoding="UTF-8"?>"#;
        assert!(
            text.starts_with(declaration),
            "{part_name}: missing XML declaration"
        );
        let mut pos = declaration.len();
        let mut stack: Vec<String> = Vec::new();
        let mut roots = 0usize;
        while pos < text.len() {
            if let Some(rel) = text[pos..].find('<') {
                let before = &text[pos..pos + rel];
                if stack.is_empty() {
                    assert!(
                        before.trim().is_empty(),
                        "{part_name}: text outside root element"
                    );
                }
                check_entities(part_name, before);
                pos += rel;
            } else {
                let tail = &text[pos..];
                assert!(stack.is_empty(), "{part_name}: unclosed tags {stack:?}");
                assert!(
                    tail.trim().is_empty(),
                    "{part_name}: text after root element"
                );
                break;
            }
            if let Some(after) = text[pos..].strip_prefix("<?") {
                let end = after
                    .find("?>")
                    .unwrap_or_else(|| panic!("{part_name}: unterminated instruction"));
                pos += 2 + end + 2;
            } else if let Some(after) = text[pos..].strip_prefix("<!--") {
                let end = after
                    .find("-->")
                    .unwrap_or_else(|| panic!("{part_name}: unterminated comment"));
                pos += 4 + end + 3;
            } else if let Some(after) = text[pos..].strip_prefix("<!DOCTYPE") {
                let end = after
                    .find('>')
                    .unwrap_or_else(|| panic!("{part_name}: unterminated doctype"));
                pos += 9 + end + 1;
            } else if let Some(after) = text[pos..].strip_prefix("</") {
                let end = after
                    .find('>')
                    .unwrap_or_else(|| panic!("{part_name}: unterminated close tag"));
                let name = &after[..end];
                let expected = stack
                    .pop()
                    .unwrap_or_else(|| panic!("{part_name}: unexpected </{name}>"));
                assert_eq!(name, expected, "{part_name}: mismatched close tag");
                pos += 2 + end + 1;
            } else {
                let bytes = text.as_bytes();
                let mut end = pos + 1;
                let mut quote = 0u8;
                while end < bytes.len() {
                    let byte = bytes[end];
                    if quote != 0 {
                        if byte == quote {
                            quote = 0;
                        }
                    } else if byte == b'"' || byte == b'\'' {
                        quote = byte;
                    } else if byte == b'>' {
                        break;
                    }
                    end += 1;
                }
                assert!(end < bytes.len(), "{part_name}: unterminated start tag");
                let mut tag = &text[pos + 1..end];
                let self_closing = tag.ends_with('/');
                if self_closing {
                    tag = &tag[..tag.len() - 1];
                }
                let name_end = tag
                    .find(|ch: char| !is_xml_name_char(ch))
                    .unwrap_or(tag.len());
                let name = &tag[..name_end];
                assert!(!name.is_empty(), "{part_name}: empty tag name");
                check_attributes(part_name, &tag[name_end..]);
                if stack.is_empty() {
                    roots += 1;
                }
                if !self_closing {
                    stack.push(name.to_string());
                }
                pos = end + 1;
            }
        }
        assert!(stack.is_empty(), "{part_name}: unclosed tags {stack:?}");
        assert_eq!(roots, 1, "{part_name}: expected exactly one root element");
    }

    fn validate_epub_package(
        story: &Story,
        cover: Option<&[u8]>,
        parts: &[(String, Vec<u8>)],
    ) {
        let cover = cover.filter(|bytes| !bytes.is_empty());
        let has_cover = cover.is_some();
        assert_eq!(parts[0].0, "mimetype");
        assert_eq!(parts[0].1, b"application/epub+zip");

        let mut actual_names: Vec<String> =
            parts.iter().map(|(name, _)| name.clone()).collect();
        let total = actual_names.len();
        actual_names.sort();
        actual_names.dedup();
        assert_eq!(actual_names.len(), total, "duplicate part names");

        let mut expected_names: Vec<String> = [
            "mimetype",
            "META-INF/container.xml",
            "OEBPS/content.opf",
            "OEBPS/nav.xhtml",
            "OEBPS/toc.ncx",
            "OEBPS/styles.css",
            "OEBPS/title.xhtml",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        if has_cover {
            expected_names.push("OEBPS/cover.jpg".into());
            expected_names.push("OEBPS/cover.xhtml".into());
        }
        for i in 0..story.chapters.len() {
            expected_names.push(format!("OEBPS/chapter-{:03}.xhtml", i + 1));
        }
        expected_names.sort();
        assert_eq!(actual_names, expected_names, "part set");

        for (name, bytes) in parts {
            assert!(!bytes.is_empty(), "{name}: empty part");
            if [".xml", ".xhtml", ".opf", ".ncx"]
                .iter()
                .any(|extension| name.ends_with(extension))
            {
                let text =
                    std::str::from_utf8(bytes).unwrap_or_else(|_| panic!("{name}: not UTF-8"));
                assert_well_formed_xml(name, text);
                if name.starts_with("OEBPS/") && name.ends_with(".xhtml") {
                    assert!(
                        text.contains(
                            "<link rel=\"stylesheet\" type=\"text/css\" href=\"styles.css\"/>"
                        ),
                        "{name}: missing stylesheet link"
                    );
                }
            }
        }
        assert!(part(parts, "OEBPS/styles.css")
            .contains("p.center { text-align: center; text-indent: 0; }"));

        let container = part(parts, "META-INF/container.xml");
        assert!(container.contains("full-path=\"OEBPS/content.opf\""));
        assert!(container.contains("media-type=\"application/oebps-package+xml\""));

        let opf = part(parts, "OEBPS/content.opf");
        let mut ids: Vec<String> = Vec::new();
        let mut hrefs: Vec<String> = Vec::new();
        for line in opf
            .lines()
            .map(str::trim_start)
            .filter(|line| line.starts_with("<item "))
        {
            let id = attr(line, "id=\"").to_string();
            let href = attr(line, "href=\"").to_string();
            let media_type = attr(line, "media-type=\"");
            assert!(!ids.contains(&id), "duplicate manifest id {id}");
            ids.push(id);
            assert!(
                parts
                    .iter()
                    .any(|(name, _)| name == &format!("OEBPS/{href}")),
                "manifest href {href} missing"
            );
            if href == "nav.xhtml" {
                assert_eq!(media_type, "application/xhtml+xml");
                assert!(line.contains("properties=\"nav\""));
            } else if href == "toc.ncx" {
                assert_eq!(media_type, "application/x-dtbncx+xml");
            } else if href == "styles.css" {
                assert_eq!(media_type, "text/css");
            } else if href == "cover.jpg" {
                assert_eq!(media_type, "image/jpeg");
                assert!(line.contains("properties=\"cover-image\""));
            } else {
                assert_eq!(media_type, "application/xhtml+xml");
            }
            hrefs.push(href);
        }
        let mut expected_hrefs: Vec<String> = ["nav.xhtml", "toc.ncx", "styles.css", "title.xhtml"]
            .into_iter()
            .map(str::to_string)
            .collect();
        if has_cover {
            expected_hrefs.push("cover.jpg".into());
            expected_hrefs.push("cover.xhtml".into());
        }
        for i in 0..story.chapters.len() {
            expected_hrefs.push(format!("chapter-{:03}.xhtml", i + 1));
        }
        hrefs.sort();
        expected_hrefs.sort();
        assert_eq!(hrefs, expected_hrefs, "manifest hrefs");

        let spine = &opf[opf.find("<spine toc=\"ncx\">").expect("spine open")..];
        let spine = &spine[..spine.find("</spine>").expect("spine close")];
        let spine_refs: Vec<&str> = spine
            .lines()
            .filter(|line| line.contains("<itemref "))
            .map(|line| attr(line, "idref=\""))
            .collect();
        let mut expected_refs: Vec<String> = Vec::new();
        if has_cover {
            expected_refs.push("cover".into());
        }
        expected_refs.push("title".into());
        expected_refs.push("nav".into());
        for i in 0..story.chapters.len() {
            expected_refs.push(format!("chapter-{:03}", i + 1));
        }
        assert_eq!(
            spine_refs,
            expected_refs.iter().map(String::as_str).collect::<Vec<_>>(),
            "spine order"
        );
        for idref in &spine_refs {
            assert!(
                ids.iter().any(|id| id.as_str() == *idref),
                "spine idref {idref} missing in manifest"
            );
        }

        let nav = part(parts, "OEBPS/nav.xhtml");
        assert!(nav.contains("<nav epub:type=\"toc\" id=\"toc\">"));
        let nav_hrefs: Vec<&str> = nav
            .split("<a href=\"")
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap())
            .collect();
        let mut expected_links: Vec<String> = Vec::new();
        if has_cover {
            expected_links.push("cover.xhtml".into());
        }
        if !story.chapters.is_empty() {
            expected_links.push("title.xhtml".into());
            expected_links.push("nav.xhtml".into());
        }
        for i in 0..story.chapters.len() {
            expected_links.push(format!("chapter-{:03}.xhtml", i + 1));
        }
        assert_eq!(
            nav_hrefs,
            expected_links.iter().map(String::as_str).collect::<Vec<_>>(),
            "nav links"
        );
        for href in &nav_hrefs {
            assert!(
                parts
                    .iter()
                    .any(|(name, _)| name == &format!("OEBPS/{href}")),
                "nav link {href} missing"
            );
        }

        let ncx = part(parts, "OEBPS/toc.ncx");
        let ncx_srcs: Vec<&str> = ncx
            .split("<content src=\"")
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap())
            .collect();
        assert_eq!(
            ncx_srcs,
            expected_links.iter().map(String::as_str).collect::<Vec<_>>(),
            "ncx targets"
        );
        let orders: Vec<usize> = ncx
            .split("playOrder=\"")
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap().parse().expect("playOrder"))
            .collect();
        assert_eq!(
            orders,
            (1..=expected_links.len()).collect::<Vec<_>>(),
            "ncx playOrder"
        );
        let id_marker = "<dc:identifier id=\"bookid\">";
        let id_start = opf.find(id_marker).expect("dc:identifier") + id_marker.len();
        let id_end = id_start + opf[id_start..].find("</dc:identifier>").expect("id close");
        let identifier = &opf[id_start..id_end];
        assert!(ncx.contains(&format!(
            "<meta name=\"dtb:uid\" content=\"{identifier}\"/>"
        )));

        if let Some(jpeg) = cover {
            assert_eq!(part_bytes(parts, "OEBPS/cover.jpg"), jpeg);
            let cover_doc = part(parts, "OEBPS/cover.xhtml");
            assert!(cover_doc.contains("<img src=\"cover.jpg\""));
            assert!(opf.contains("<itemref idref=\"cover\"/>"));
            assert!(opf.contains("href=\"cover.xhtml\""));
            assert!(opf.contains("type=\"cover\""));
        } else {
            assert!(
                actual_names
                    .iter()
                    .all(|name| name != "OEBPS/cover.jpg" && name != "OEBPS/cover.xhtml")
            );
            assert!(!opf.contains("cover-image"));
            assert!(!opf.contains("idref=\"cover\""));
        }
    }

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

    #[test]
    fn an_empty_cover_is_ignored() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = epub_parts_with_cover(&story, Some(&[]));
        let names: Vec<&str> = parts.iter().map(|(n, _)| n.as_str()).collect();
        assert!(!names.contains(&"OEBPS/cover.jpg"));
        assert!(!names.contains(&"OEBPS/cover.xhtml"));
        let opf = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| n == "OEBPS/content.opf")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(!opf.contains("cover-image"));
        assert!(opf.find("idref=\"title\"").unwrap() < opf.find("idref=\"nav\"").unwrap());
    }

    #[test]
    fn xml_text_drops_characters_xml_cannot_carry() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.title = "A\u{000B}B\u{FFFF}C".to_string();
        story.premise = "P\u{0001}Q".to_string();
        story.chapters[0].title = "T\u{000C}U".to_string();
        story.chapters[0].body = "one\ntwo\u{0007}three".to_string();
        for (name, bytes) in epub_parts_with_cover(&story, None) {
            let text = String::from_utf8_lossy(&bytes);
            for bad in ['\u{0001}', '\u{0007}', '\u{000B}', '\u{000C}', '\u{FFFF}'] {
                assert!(
                    !text.contains(bad),
                    "{name} still carries U+{:04X}",
                    bad as u32
                );
            }
        }
        let parts = epub_parts(&story);
        let chapter = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| n == "OEBPS/chapter-001.xhtml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(chapter.contains("<h1>T U</h1>"));
        assert!(chapter.contains("<p>one two three</p>"));
    }

    #[test]
    fn manifest_and_spine_point_at_existing_parts() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = epub_parts_with_cover(&story, Some(b"\xFF\xD8\xFF\xD9"));
        let names: Vec<&str> = parts.iter().map(|(n, _)| n.as_str()).collect();
        let opf = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| n == "OEBPS/content.opf")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        let between = |line: &str, key: &str| -> Option<String> {
            let start = line.find(key)? + key.len();
            let end = line[start..].find('"')? + start;
            Some(line[start..end].to_string())
        };
        let mut ids = Vec::new();
        for line in opf.lines() {
            if line.contains("<item ") {
                if let Some(href) = between(line, "href=\"") {
                    let part = format!("OEBPS/{href}");
                    assert!(names.iter().any(|name| *name == part), "missing {href}");
                }
                if let Some(id) = between(line, " id=\"") {
                    ids.push(id);
                }
            }
        }
        for line in opf.lines() {
            if line.contains("<itemref ") {
                let idref = between(line, "idref=\"").expect("itemref id");
                assert!(ids.contains(&idref), "spine points at unknown id {idref}");
            }
        }
    }

    #[test]
    fn centered_bbcode_lines_become_centered_xhtml_paragraphs() {
        let mut story = sample_story();
        story.chapters.truncate(1);
        let chapter = &mut story.chapters[0];
        chapter.body =
            "Küste\r\n\r\n[center][b]My little Pony[/b][/center]\r\n\r\n[center][i]Inquisition[/i][/center]\r\n\r\nDanach"
                .into();
        chapter.formats.clear();

        let parts = epub_parts(&story);
        let doc = part(&parts, "OEBPS/chapter-001.xhtml");
        for tag in [
            "[center]", "[/center]", "[b]", "[/b]", "[i]", "[/i]",
        ] {
            assert!(!doc.contains(tag), "raw tag {tag} leaked into chapter XHTML");
        }
        assert!(doc.contains("<p>Küste</p>"));
        assert!(doc.contains("<p class=\"center\"><strong>My little Pony</strong></p>"));
        assert!(doc.contains("<p class=\"center\"><em>Inquisition</em></p>"));
        assert!(doc.contains("<p>Danach</p>"));
        assert!(part(&parts, "OEBPS/styles.css")
            .contains("p.center { text-align: center; text-indent: 0; }"));
    }

    #[test]
    fn native_runs_merge_with_tag_formatting_and_unicode_offsets() {
        let mut story = sample_story();
        story.chapters.truncate(1);
        let body = "Grüße 🦊\r\n\r\n[b]fett[/b]\r\n\r\n[CENTER][B][i][u]Öl & Maß[/u][/I][/b][/CENTER]\r\n\r\n[center][b]Titel[/b][/center]\r\n\r\nMira und Maß";
        let chapter = &mut story.chapters[0];
        chapter.body = body.to_string();
        let span = |needle: &str| {
            let start = body[..body.find(needle).unwrap()].chars().count();
            start..start + needle.chars().count()
        };
        let last_mass = {
            let start = body[..body.rfind("Maß").unwrap()].chars().count();
            start..start + "Maß".chars().count()
        };
        let format = |bold: bool, italic: bool, underline: bool| RunFormat {
            bold,
            italic,
            underline,
        };
        let run = |start: usize, end: usize, format: RunFormat| FormatRun {
            start,
            end,
            format,
        };
        chapter.formats = vec![
            run(span("fett").start, span("fett").end, format(false, true, false)),
            run(span("Titel").start, span("Titel").end, format(false, false, true)),
            run(span("und").start, span("und").end, format(false, true, false)),
            run(last_mass.start, last_mass.end, format(false, false, true)),
        ];

        let parts = epub_parts(&story);
        let doc = part(&parts, "OEBPS/chapter-001.xhtml");
        for tag in [
            "[b]", "[/b]", "[center]", "[/center]", "[CENTER]", "[B]", "[/I]", "[/CENTER]",
        ] {
            assert!(!doc.contains(tag), "raw tag {tag} leaked into chapter XHTML");
        }
        assert!(doc.contains("<p>Grüße 🦊</p>"));
        assert!(doc.contains("<p><strong><em>fett</em></strong></p>"));
        assert!(doc.contains(
            "<p class=\"center\"><strong><em><u>Öl &amp; Maß</u></em></strong></p>"
        ));
        assert!(doc.contains("<p class=\"center\"><strong><u>Titel</u></strong></p>"));
        assert!(doc.contains("<p>Mira <em>und</em> <u>Maß</u></p>"));
        validate_epub_package(&story, None, &parts);
    }

    #[test]
    fn inline_italic_words_leave_commas_and_and_plain() {
        let mut story = sample_story();
        story.chapters.truncate(1);
        let chapter = &mut story.chapters[0];
        chapter.body = "[i]dinokm[/i], [i]drem[/i] and [i]lok[/i]".into();
        chapter.formats.clear();

        let parts = epub_parts(&story);
        let doc = part(&parts, "OEBPS/chapter-001.xhtml");
        for tag in ["[i]", "[/i]"] {
            assert!(!doc.contains(tag), "raw tag {tag} leaked into chapter XHTML");
        }
        assert!(
            doc.contains("<p><em>dinokm</em>, <em>drem</em> and <em>lok</em></p>"),
            "inline italics must not swallow commas or 'and':\n{doc}"
        );
        validate_epub_package(&story, None, &parts);
    }

    #[test]
    fn nested_and_mixed_inline_tags_become_native_xhtml_spans() {
        let mut story = sample_story();
        story.chapters.truncate(1);
        let chapter = &mut story.chapters[0];
        chapter.body = "A [b]fett [i]auch kursiv[/i][/b] und [u]unter [b]fett[/b][/u] [i][u]beide[/u][/i] Ende".into();
        chapter.formats.clear();

        let parts = epub_parts(&story);
        let doc = part(&parts, "OEBPS/chapter-001.xhtml");
        for tag in ["[b]", "[/b]", "[i]", "[/i]", "[u]", "[/u]"] {
            assert!(!doc.contains(tag), "raw tag {tag} leaked into chapter XHTML");
        }
        assert!(
            doc.contains(
                "<p>A <strong>fett </strong><strong><em>auch kursiv</em></strong> und <u>unter </u><strong><u>fett</u></strong> <em><u>beide</u></em> Ende</p>"
            ),
            "nested inline spans are wrong:\n{doc}"
        );
        validate_epub_package(&story, None, &parts);
    }

    #[test]
    fn native_runs_merge_with_inline_tags_and_unicode_text() {
        let mut story = sample_story();
        story.chapters.truncate(1);
        let body = "Grüße 🦊 [i]zwei[/i] Wörter [b]fett[/b] Ende";
        let chapter = &mut story.chapters[0];
        chapter.body = body.to_string();
        let start_of = |needle: &str| body[..body.find(needle).unwrap()].chars().count();
        let len = |text: &str| text.chars().count();
        let run = |start: usize, end: usize, format: RunFormat| FormatRun {
            start,
            end,
            format,
        };
        let underline = RunFormat {
            underline: true,
            ..Default::default()
        };
        let bold = RunFormat {
            bold: true,
            ..Default::default()
        };
        let zwei = start_of("zwei");
        let woerter = start_of("Wörter");
        let bold_tag = start_of("[b]fett[/b]");
        chapter.formats = vec![
            run(0, len("Grüße"), underline),
            run(zwei, zwei + len("zwei"), bold),
            run(
                woerter,
                woerter + len("Wörter"),
                RunFormat {
                    italic: true,
                    underline: true,
                    ..Default::default()
                },
            ),
            run(
                woerter + len("Wörter"),
                bold_tag + len("[b]fett[/b]"),
                underline,
            ),
        ];

        let parts = epub_parts(&story);
        let doc = part(&parts, "OEBPS/chapter-001.xhtml");
        for tag in ["[i]", "[/i]", "[b]", "[/b]"] {
            assert!(!doc.contains(tag), "raw tag {tag} leaked into chapter XHTML");
        }
        assert!(
            doc.contains(
                "<p><u>Grüße</u> 🦊 <strong><em>zwei</em></strong> <em><u>Wörter</u></em><u> </u><strong><u>fett</u></strong> Ende</p>"
            ),
            "native runs did not merge with inline and Unicode offsets:\n{doc}"
        );
        validate_epub_package(&story, None, &parts);
    }

    #[test]
    fn centered_lines_keep_inline_spans_and_escape_unicode() {
        let mut story = sample_story();
        story.chapters.truncate(1);
        let chapter = &mut story.chapters[0];
        chapter.body =
            "Vorher\n\n[center]Grüße 😀 [i]Öl & Maß[/i] und [b]日本語[/b][/center]\n\nNachher".into();
        chapter.formats.clear();

        let parts = epub_parts(&story);
        let doc = part(&parts, "OEBPS/chapter-001.xhtml");
        assert!(doc.contains("<p>Vorher</p>"));
        assert!(doc.contains(
            "<p class=\"center\">Grüße 😀 <em>Öl &amp; Maß</em> und <strong>日本語</strong></p>"
        ), "centered inline spans are wrong:\n{doc}");
        assert!(doc.contains("<p>Nachher</p>"));
        for tag in ["[center]", "[/center]", "[i]", "[/i]", "[b]", "[/b]"] {
            assert!(!doc.contains(tag), "raw tag {tag} leaked into chapter XHTML");
        }
        validate_epub_package(&story, None, &parts);
    }

    #[test]
    fn literal_brackets_and_unclosed_tags_follow_the_shared_parser() {
        let mut story = sample_story();
        story.chapters.truncate(1);
        let chapter = &mut story.chapters[0];
        chapter.body =
            "A [note]\ncontinues.\n\n[center]unclosed\n\n[b]one[/b] [b]two[/b]".into();
        chapter.formats.clear();

        let parts = epub_parts(&story);
        let doc = part(&parts, "OEBPS/chapter-001.xhtml");
        assert!(doc.contains("<p>A [note] continues.</p>"));
        assert!(doc.contains("<p class=\"center\">unclosed</p>"));
        assert!(doc.contains("<p><strong>one</strong> <strong>two</strong></p>"));
        for tag in ["[center]", "[b]", "[/b]"] {
            assert!(!doc.contains(tag), "raw tag {tag} leaked into chapter XHTML");
        }
        validate_epub_package(&story, None, &parts);
    }

    #[test]
    fn unicode_and_markup_characters_are_escaped_in_every_part() {
        let mut story = sample_story();
        story.title = "Grüße & <Welt> \"🌍\" 'x'".into();
        story.premise = "Vor & Nach\n<Zeile>".into();
        story.chapters.truncate(1);
        let chapter = &mut story.chapters[0];
        chapter.title = "Kapitel <1> & \"Ö\"".into();
        chapter.body = "Text mit & < > \" ' und 😀\n\n[center][b]Öl & Maß[/b][/center]".into();
        chapter.formats.clear();
        let jpeg = b"\xFF\xD8\xFF\xD9";

        let parts = epub_parts_with_cover(&story, Some(jpeg));
        validate_epub_package(&story, Some(jpeg), &parts);
        let escaped_title = "Grüße &amp; &lt;Welt&gt; &quot;🌍&quot; &apos;x&apos;";
        for name in [
            "OEBPS/content.opf",
            "OEBPS/nav.xhtml",
            "OEBPS/toc.ncx",
            "OEBPS/title.xhtml",
            "OEBPS/cover.xhtml",
        ] {
            assert!(
                part(&parts, name).contains(escaped_title),
                "{name} lost the escaped story title"
            );
        }
        let title_doc = part(&parts, "OEBPS/title.xhtml");
        assert!(title_doc.contains("<p>Vor &amp; Nach &lt;Zeile&gt;</p>"));
        let doc = part(&parts, "OEBPS/chapter-001.xhtml");
        assert!(doc.contains("<h1>Kapitel &lt;1&gt; &amp; &quot;Ö&quot;</h1>"));
        assert!(doc.contains("<p>Text mit &amp; &lt; &gt; &quot; &apos; und 😀</p>"));
        assert!(doc.contains("<p class=\"center\"><strong>Öl &amp; Maß</strong></p>"));
        for name in ["OEBPS/nav.xhtml", "OEBPS/toc.ncx"] {
            assert!(
                part(&parts, name).contains("Kapitel &lt;1&gt; &amp; &quot;Ö&quot;"),
                "{name} lost the escaped chapter title"
            );
        }
    }

    #[test]
    fn all_package_variants_are_well_formed_and_manifest_consistent() {
        let mut story = sample_story();
        story.title = "Grüße & <Welt>".into();
        story.premise = "Vor & Nach".into();
        if let Some(chapter) = story.chapters.first_mut() {
            chapter.title = "Eins & <Start>".into();
            chapter.body = "Text & <mehr>\r\n[center][u]Unter & Strich[/u][/center]".into();
            chapter.formats.clear();
        }
        let jpeg = b"\xFF\xD8\xFF\xD9";

        let with_cover = epub_parts_with_cover(&story, Some(jpeg));
        validate_epub_package(&story, Some(jpeg), &with_cover);
        validate_epub_package(&story, None, &epub_parts(&story));
        validate_epub_package(&story, None, &epub_parts_with_cover(&story, Some(&[])));

        let mut chapterless = story.clone();
        chapterless.chapters.clear();
        validate_epub_package(&chapterless, None, &epub_parts(&chapterless));
        let chapterless_cover = epub_parts_with_cover(&chapterless, Some(jpeg));
        validate_epub_package(&chapterless, Some(jpeg), &chapterless_cover);
    }

    #[test]
    fn empty_and_long_chapter_bodies_keep_their_text() {
        let mut story = sample_story();
        while story.chapters.len() < 2 {
            let chapter = story.chapters[0].clone();
            story.chapters.push(chapter);
        }
        story.chapters.truncate(2);
        story.chapters[0].title = "Leer".into();
        story.chapters[0].body.clear();
        story.chapters[0].formats.clear();

        let long_para = format!("{}ENDE", "Wort & <x> äöü 😀 ".repeat(2000));
        let long_centered = format!("[center][b]{}[/b][/center]", "Lang ".repeat(5000));
        story.chapters[1].title = "Lang & <Titel>".into();
        story.chapters[1].body = format!("{long_para}\r\n\r\n{long_centered}");
        story.chapters[1].formats.clear();

        let parts = epub_parts(&story);
        validate_epub_package(&story, None, &parts);
        let empty = part(&parts, "OEBPS/chapter-001.xhtml");
        assert!(empty.contains("<h1>Leer</h1>"));
        assert!(!empty.contains("<p"));

        let long = part(&parts, "OEBPS/chapter-002.xhtml");
        assert!(long.contains("<h1>Lang &amp; &lt;Titel&gt;</h1>"));
        let expected_plain = format!(
            "<p>{}ENDE</p>",
            "Wort &amp; &lt;x&gt; äöü 😀 ".repeat(2000)
        );
        assert!(long.contains(&expected_plain), "long paragraph was altered");
        assert_eq!(long.matches("<p class=\"center\">").count(), 1);
        assert!(long.contains("<p class=\"center\"><strong>Lang Lang "));
        for tag in ["[center]", "[/center]", "[b]", "[/b]"] {
            assert!(!long.contains(tag), "raw tag {tag} leaked from long line");
        }
    }

    #[test]
    fn exporting_epub_creates_replaces_and_recreates_the_file() {
        let dir = temp_dir("file");
        let mut first = sample_story();
        first.title = "Erste Fassung".into();
        first.chapters.truncate(2);
        first.chapters[0].title = "Start".into();
        first.chapters[0].body = format!(
            "[center][i]Stern 💫[/i][/center]\r\n\r\n{}",
            "Erster Text. ".repeat(200)
        );
        first.chapters[0].formats.clear();
        let jpeg = b"\xFF\xD8\xFF\xD9";

        let path = crate::model::export_epub_with_cover(&first, "Buch.epub", &dir, Some(jpeg))
            .expect("first export");
        assert_eq!(path, dir.join("Buch.epub"));
        let first_bytes = fs::read(&path).expect("read first export");
        let first_entries = read_stored_zip(&first_bytes);
        assert_eq!(first_entries, epub_parts_with_cover(&first, Some(jpeg)));
        validate_epub_package(&first, Some(jpeg), &first_entries);
        assert!(first_entries.iter().any(|(name, _)| name == "OEBPS/chapter-002.xhtml"));

        let mut second = sample_story();
        second.title = "Zweite Fassung & mehr".into();
        second.premise = "Kürzer.".into();
        second.chapters.truncate(1);
        second.chapters[0].title = "Neu".into();
        second.chapters[0].body =
            "[center][b]Kurz[/b][/center]\n\n[i]dinokm[/i], [i]drem[/i] and [i]lok[/i]".into();
        second.chapters[0].formats.clear();

        let same_path = crate::model::export_epub(&second, "Buch", &dir).expect("replace export");
        assert_eq!(same_path, path);
        let second_bytes = fs::read(&path).expect("read replacement");
        assert_ne!(first_bytes, second_bytes);
        let second_entries = read_stored_zip(&second_bytes);
        assert_eq!(second_entries, epub_parts(&second));
        validate_epub_package(&second, None, &second_entries);
        for old in [
            "OEBPS/cover.jpg",
            "OEBPS/cover.xhtml",
            "OEBPS/chapter-002.xhtml",
        ] {
            assert!(
                !second_entries.iter().any(|(name, _)| name == old),
                "replaced file kept old part {old}"
            );
        }
        assert!(part(&second_entries, "OEBPS/content.opf").contains("Zweite Fassung &amp; mehr"));
        let replaced_chapter = part(&second_entries, "OEBPS/chapter-001.xhtml");
        assert!(replaced_chapter.contains("<p class=\"center\"><strong>Kurz</strong></p>"));
        assert!(replaced_chapter
            .contains("<p><em>dinokm</em>, <em>drem</em> and <em>lok</em></p>"));

        fs::remove_file(&path).expect("remove exported file");
        assert!(!path.exists());
        let recreated = crate::model::export_epub(&second, "Buch", &dir).expect("recreate export");
        assert_eq!(recreated, path);
        let third_bytes = fs::read(&path).expect("read recreated export");
        assert_eq!(third_bytes, second_bytes, "export must be deterministic");
        validate_epub_package(&second, None, &read_stored_zip(&third_bytes));

        let nested = dir.join("neu").join("unterordner");
        let nested_path =
            crate::model::export_epub(&second, "Buch", &nested).expect("nested export");
        assert_eq!(nested_path, nested.join("Buch.epub"));
        assert_eq!(fs::read(&nested_path).expect("read nested export"), second_bytes);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "writes a synthetic .epub for independent external validators"]
    fn export_synthetic_epub_fixture_for_external_validation() {
        let dir = std::env::var_os("FENSTEAD_EPUB_FIXTURE_DIR")
            .map(PathBuf::from)
            .expect("set FENSTEAD_EPUB_FIXTURE_DIR");
        let mut story = sample_story();
        story.title = "Prüfung & <XML> \"Titel\" 😀".to_string();
        story.premise = "Eine Prämisse mit & <Zeichen> und Ümläuten.".to_string();
        let base = story.chapters[0].clone();
        story.chapters.clear();

        let mut empty = base.clone();
        empty.title = "Leer & <still>".to_string();
        empty.body.clear();
        empty.formats.clear();
        story.chapters.push(empty);

        let mut centered = base.clone();
        centered.title = "Zentriert".to_string();
        centered.body = "Küste\r\n\r\n[center][b]My little Pony[/b][/center]\r\n\r\n[center][i]Inquisition[/i][/center]\r\n\r\n[center][u]Unterstrichen[/u][/center]\r\n\r\nDanach".to_string();
        centered.formats = vec![FormatRun {
            start: centered.body.chars().count() - 6,
            end: centered.body.chars().count(),
            format: RunFormat {
                italic: true,
                ..Default::default()
            },
        }];
        story.chapters.push(centered);

        let mut inline = base.clone();
        inline.title = "Inline".to_string();
        inline.body = "[i]dinokm[/i], [i]drem[/i] and [i]lok[/i]\n\nNormal [b]fett [i]und kursiv[/i][/b] und [u]unter[/u] Ende".to_string();
        inline.formats.clear();
        story.chapters.push(inline);

        let mut unicode = base.clone();
        unicode.title = "Unicode Ω 😀".to_string();
        unicode.body = "Grüße 😀 日本語 العربية עברית e\u{0301}\nweiche Zeile\tmit Tab\u{0001}und Steuerzeichen\u{FFFF}\n\n[center][b]Ende[/b][/center]".to_string();
        unicode.formats.clear();
        story.chapters.push(unicode);

        let mut long = base.clone();
        long.title = "Lang".to_string();
        long.body = (0..800)
            .map(|i| format!("Absatz {i:04} mit etwas Text für die Prüfung."))
            .collect::<Vec<_>>()
            .join("\n\n");
        long.formats.clear();
        story.chapters.push(long);

        for i in 0..9 {
            let mut extra = base.clone();
            extra.title = format!("Teil {} & <Ende> \"{}\"", i + 1, i + 1);
            extra.body = format!("Kapitel {}, Absatz eins.\n\nAbsatz zwei.", i + 1);
            extra.formats.clear();
            story.chapters.push(extra);
        }

        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
            .encode_image(&image::RgbImage::new(64, 96))
            .expect("cover jpeg");
        let path = crate::model::export_epub_with_cover(&story, "Validierung", &dir, Some(&jpeg))
            .expect("export fixture");
        assert!(path.exists());
    }
}
