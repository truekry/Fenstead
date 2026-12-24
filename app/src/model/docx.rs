//! DOCX package parts: turns a `Story` into the eight OOXML parts that make
//! up a `.docx` file. No ZIP writing here — the caller packages the parts.

use super::*;

pub(crate) fn docx_parts(story: &Story) -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("[Content_Types].xml", content_types().into_bytes()),
        ("_rels/.rels", rels_root().into_bytes()),
        ("docProps/core.xml", core_xml(story).into_bytes()),
        ("docProps/app.xml", app_xml().into_bytes()),
        ("word/document.xml", document_xml(story).into_bytes()),
        ("word/styles.xml", styles_xml().into_bytes()),
        ("word/settings.xml", settings_xml().into_bytes()),
        ("word/_rels/document.xml.rels", document_rels().into_bytes()),
    ]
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
            // XML 1.0 forbids most control characters, and Word treats a
            // literal line break inside w:t as text, not as a paragraph
            // break. Both become a plain space so the prose stays one line.
            '\t' | '\n' | '\r' => out.push(' '),
            '\u{0000}'..='\u{001F}' | '\u{FFFE}' | '\u{FFFF}' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

fn xml_decl() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#
}

fn content_types() -> String {
    format!(
        "{}\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\n\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>\n\
         <Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\n\
         <Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/>\n\
         <Override PartName=\"/word/settings.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml\"/>\n\
         <Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/>\n\
         <Override PartName=\"/docProps/app.xml\" ContentType=\"application/vnd.openxmlformats-extended-properties+xml\"/>\n\
         </Types>",
        xml_decl()
    )
}

fn rels_root() -> String {
    format!(
        "{}\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n\
         <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\n\
         <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/>\n\
         <Relationship Id=\"rId3\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties\" Target=\"docProps/app.xml\"/>\n\
         </Relationships>",
        xml_decl()
    )
}

fn core_xml(story: &Story) -> String {
    format!(
        "{}\n<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n\
         <dc:title>{}</dc:title>\n\
         <dc:creator>Fenstead</dc:creator>\n\
         </cp:coreProperties>",
        xml_decl(),
        esc(&story.title)
    )
}

fn app_xml() -> String {
    format!(
        "{}\n<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\" xmlns:vt=\"http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes\">\n\
         <Application>Fenstead</Application>\n\
         </Properties>",
        xml_decl()
    )
}

fn settings_xml() -> String {
    format!(
        "{}\n<w:settings xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"/>",
        xml_decl()
    )
}

fn document_rels() -> String {
    format!(
        "{}\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n\
         <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\n\
         <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings\" Target=\"settings.xml\"/>\n\
         </Relationships>",
        xml_decl()
    )
}

fn styles_xml() -> String {
    format!(
        "{}\n<w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\n\
         <w:docDefaults>\n\
         <w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Calibri\" w:hAnsi=\"Calibri\" w:cs=\"Calibri\" w:eastAsia=\"Calibri\"/><w:sz w:val=\"22\"/></w:rPr></w:rPrDefault>\n\
         <w:pPrDefault><w:pPr><w:spacing w:after=\"200\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault>\n\
         </w:docDefaults>\n\
         <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\">\n\
         <w:name w:val=\"Normal\"/><w:qFormat/>\n\
         </w:style>\n\
         <w:style w:type=\"paragraph\" w:styleId=\"Title\">\n\
         <w:name w:val=\"Title\"/><w:basedOn w:val=\"Normal\"/><w:qFormat/>\n\
         <w:pPr><w:spacing w:after=\"240\"/></w:pPr>\n\
         <w:rPr><w:b/><w:sz w:val=\"56\"/></w:rPr>\n\
         </w:style>\n\
         <w:style w:type=\"paragraph\" w:styleId=\"Heading1\">\n\
         <w:name w:val=\"Heading1\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:qFormat/>\n\
         <w:pPr><w:keepNext/><w:outlineLvl w:val=\"0\"/></w:pPr>\n\
         <w:rPr><w:b/><w:sz w:val=\"32\"/></w:rPr>\n\
         </w:style>\n\
         <w:style w:type=\"paragraph\" w:styleId=\"TOCHeading\">\n\
         <w:name w:val=\"TOCHeading\"/><w:basedOn w:val=\"Normal\"/><w:qFormat/>\n\
         <w:pPr><w:keepNext/></w:pPr>\n\
         <w:rPr><w:b/><w:sz w:val=\"28\"/></w:rPr>\n\
         </w:style>\n\
         <w:style w:type=\"paragraph\" w:styleId=\"TOC1\">\n\
         <w:name w:val=\"TOC1\"/><w:basedOn w:val=\"Normal\"/>\n\
         <w:pPr><w:ind w:left=\"0\"/></w:pPr>\n\
         </w:style>\n\
         </w:styles>",
        xml_decl()
    )
}

fn document_xml(story: &Story) -> String {
    let mut s = String::new();
    s.push_str(xml_decl());
    s.push_str(
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:body>"#,
    );

    // Title page.
    s.push_str("<w:p><w:pPr><w:pStyle w:val=\"Title\"/></w:pPr><w:r><w:t xml:space=\"preserve\">");
    s.push_str(&esc(&story.title));
    s.push_str("</w:t></w:r></w:p>");
    if !story.premise.trim().is_empty() {
        s.push_str("<w:p><w:r><w:rPr><w:i/></w:rPr><w:t xml:space=\"preserve\">");
        s.push_str(&esc(story.premise.trim()));
        s.push_str("</w:t></w:r></w:p>");
    }
    s.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");

    // Contents.
    s.push_str(
        "<w:p><w:pPr><w:pStyle w:val=\"TOCHeading\"/></w:pPr><w:r><w:t>Contents</w:t></w:r></w:p>",
    );
    for (i, ch) in story.chapters.iter().enumerate() {
        let anchor = format!("_Toc{:04}", i + 1);
        s.push_str(&format!(
            "<w:p><w:pPr><w:pStyle w:val=\"TOC1\"/></w:pPr><w:hyperlink w:anchor=\"{}\"><w:r><w:t xml:space=\"preserve\">{}. {}</w:t></w:r></w:hyperlink></w:p>",
            anchor,
            i + 1,
            esc(&ch.title)
        ));
    }
    s.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");

    // Chapters.
    for (i, ch) in story.chapters.iter().enumerate() {
        if i > 0 {
            s.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");
        }
        let bid = i;
        let bname = format!("_Toc{:04}", i + 1);
        s.push_str("<w:p><w:pPr><w:pStyle w:val=\"Heading1\"/></w:pPr>");
        s.push_str(&format!(
            "<w:bookmarkStart w:id=\"{}\" w:name=\"{}\"/>",
            bid, bname
        ));
        s.push_str("<w:r><w:t xml:space=\"preserve\">");
        s.push_str(&esc(&ch.title));
        s.push_str("</w:t></w:r>");
        s.push_str(&format!("<w:bookmarkEnd w:id=\"{}\"/>", bid));
        s.push_str("</w:p>");

        for paragraph in crate::pdf::rich_paragraphs(&ch.body, &ch.formats) {
            if paragraph.centered {
                s.push_str("<w:p><w:pPr><w:jc w:val=\"center\"/></w:pPr>");
            } else {
                s.push_str("<w:p>");
            }
            for span in &paragraph.spans {
                s.push_str("<w:r>");
                if span.format.bold || span.format.italic || span.format.underline {
                    s.push_str("<w:rPr>");
                    if span.format.bold {
                        s.push_str("<w:b/>");
                    }
                    if span.format.italic {
                        s.push_str("<w:i/>");
                    }
                    if span.format.underline {
                        s.push_str("<w:u w:val=\"single\"/>");
                    }
                    s.push_str("</w:rPr>");
                }
                s.push_str("<w:t xml:space=\"preserve\">");
                s.push_str(&esc(&span.text));
                s.push_str("</w:t></w:r>");
            }
            s.push_str("</w:p>");
        }
    }

    s.push_str(
        "<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/>\
         <w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/></w:sectPr>",
    );
    s.push_str("</w:body></w:document>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part_text(story: &Story, name: &str) -> String {
        let parts = docx_parts(story);
        let (_, bytes) = parts
            .into_iter()
            .find(|(part_name, _)| *part_name == name)
            .unwrap_or_else(|| panic!("missing part {name}"));
        String::from_utf8(bytes).unwrap_or_else(|_| panic!("{name} is not UTF-8"))
    }

    fn document_text(story: &Story) -> String {
        part_text(story, "word/document.xml")
    }

    fn paragraph_containing<'a>(doc: &'a str, marker: &str) -> &'a str {
        doc.split("<w:p>")
            .skip(1)
            .find(|part| part.contains(marker))
            .unwrap_or_else(|| panic!("no paragraph containing {marker:?}"))
    }

    fn paragraph_runs(paragraph: &str) -> Vec<(String, String)> {
        let mut runs: Vec<(String, String)> = Vec::new();
        let mut rest = paragraph;
        while let Some(start) = rest.find("<w:r>") {
            let after = &rest[start + "<w:r>".len()..];
            let end = after.find("</w:r>").expect("closed run");
            let inner = &after[..end];
            let (props, text_xml) = match inner.find("<w:t") {
                Some(at) => (&inner[..at], &inner[at..]),
                None => (inner, ""),
            };
            let text_start = text_xml.find('>').map(|at| at + 1).unwrap_or(0);
            let text_end = text_xml.find("</w:t>").unwrap_or(text_xml.len());
            let text = text_xml[text_start..text_end]
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&apos;", "'")
                .replace("&amp;", "&");
            let props = props.trim().to_string();
            if let Some((last_text, last_props)) = runs.last_mut() {
                if *last_props == props {
                    last_text.push_str(&text);
                    rest = &after[end + "</w:r>".len()..];
                    continue;
                }
            }
            runs.push((text, props));
            rest = &after[end + "</w:r>".len()..];
        }
        runs
    }

    fn expected_runs(expected: &[(&str, bool, bool, bool)]) -> Vec<(String, String)> {
        expected
            .iter()
            .map(|(text, bold, italic, underline)| {
                let mut props = String::new();
                if *bold || *italic || *underline {
                    props.push_str("<w:rPr>");
                    if *bold {
                        props.push_str("<w:b/>");
                    }
                    if *italic {
                        props.push_str("<w:i/>");
                    }
                    if *underline {
                        props.push_str("<w:u w:val=\"single\"/>");
                    }
                    props.push_str("</w:rPr>");
                }
                (text.to_string(), props)
            })
            .collect()
    }

    fn is_centered_paragraph(paragraph: &str) -> bool {
        paragraph.starts_with("<w:pPr><w:jc w:val=\"center\"/></w:pPr>")
    }

    #[test]
    fn docx_parts_have_every_required_part() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = docx_parts(&story);
        let names: Vec<&str> = parts.iter().map(|(n, _)| *n).collect();
        for required in [
            "[Content_Types].xml",
            "_rels/.rels",
            "docProps/core.xml",
            "docProps/app.xml",
            "word/document.xml",
            "word/styles.xml",
            "word/settings.xml",
            "word/_rels/document.xml.rels",
        ] {
            assert!(names.contains(&required), "missing {required}");
        }
        assert_eq!(parts.len(), 8);
    }

    #[test]
    fn contents_has_one_static_entry_per_chapter() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = docx_parts(&story);
        let doc = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| *n == "word/document.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        let chapter_count = story.chapters.len();
        let entry_count = doc.matches("<w:hyperlink w:anchor=").count();
        assert_eq!(entry_count, chapter_count);
        for (i, ch) in story.chapters.iter().enumerate() {
            let anchor = format!("_Toc{:04}", i + 1);
            assert!(doc.contains(&anchor));
            assert!(doc.contains(&format!("{}. {}", i + 1, ch.title)));
        }
    }

    #[test]
    fn contents_is_not_a_field() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = docx_parts(&story);
        let doc = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| *n == "word/document.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(!doc.contains("w:fldChar"));
        assert!(!doc.contains("w:instrText"));
        assert!(!doc.contains("TOC \\o"));
    }

    #[test]
    fn chapters_are_heading1_with_bookmarks() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = docx_parts(&story);
        let doc = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| *n == "word/document.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(doc.contains(r#"<w:pStyle w:val="Heading1"/>"#));
        assert!(doc.contains("_Toc0001"));
        assert!(doc.contains("_Toc0002"));
        assert!(doc.contains("_Toc0003"));
        assert!(doc.contains("The Tide Map"));
    }

    #[test]
    fn bold_italic_underline_become_run_properties() {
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
        let parts = docx_parts(&story);
        let doc = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| *n == "word/document.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(doc.contains("<w:b/>"));
        assert!(doc.contains("<w:i/>"));
        assert!(doc.contains(r#"<w:u w:val="single"/>"#));
    }

    #[test]
    fn xml_text_is_escaped() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.title = r#"A & B <C> "D" 'E'"#.to_string();
        story.chapters.clear();
        let parts = docx_parts(&story);
        let doc = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| *n == "word/document.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(doc.contains("A &amp; B &lt;C&gt; &quot;D&quot; &apos;E&apos;"));
    }

    #[test]
    fn a_story_without_chapters_still_exports() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.chapters.clear();
        let parts = docx_parts(&story);
        assert_eq!(parts.len(), 8);
        let doc = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| *n == "word/document.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(doc.contains("Contents"));
        assert!(doc.contains("TOC"));
    }

    #[test]
    fn xml_text_drops_characters_xml_cannot_carry() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.title = "A\u{000B}B\u{FFFF}C".to_string();
        story.premise = "P\u{0001}Q".to_string();
        story.chapters[0].title = "T\u{000C}U".to_string();
        story.chapters[0].body = "one\ntwo\u{0007}three".to_string();
        let parts = docx_parts(&story);
        for (name, bytes) in &parts {
            let text = String::from_utf8_lossy(bytes);
            for bad in ['\u{0001}', '\u{0007}', '\u{000B}', '\u{000C}', '\u{FFFF}'] {
                assert!(
                    !text.contains(bad),
                    "{name} still carries U+{:04X}",
                    bad as u32
                );
            }
        }
        let doc = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| *n == "word/document.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(doc.contains("A B C"));
        assert!(doc.contains("P Q"));
        assert!(doc.contains("T U"));
        assert!(doc.contains("one two three"));
    }

    #[test]
    fn contents_uses_tocheading_not_heading1() {
        let story = crate::model::Library::sample().stories[0].clone();
        let parts = docx_parts(&story);
        let doc = String::from_utf8(
            parts
                .iter()
                .find(|(n, _)| *n == "word/document.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(doc.contains(r#"<w:p><w:pPr><w:pStyle w:val="TOCHeading"/></w:pPr><w:r><w:t>Contents</w:t></w:r></w:p>"#));
        assert!(doc.contains(r#"<w:pStyle w:val="Heading1"/>"#));
    }

    #[test]
    fn centered_bbcode_lines_become_centered_styled_runs_without_tags() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.chapters.truncate(1);
        story.chapters[0].title = "Tags".to_string();
        story.chapters[0].body = "Küste\r\n\r\n[center][b]My little Pony[/b][/center]\r\n\r\n[center][i]Inquisition[/i][/center]\r\n\r\n[center][u]Link[/u][/center]\r\n\r\nDanach".to_string();
        story.chapters[0].formats.clear();
        let doc = document_text(&story);
        for tag in [
            "[center]", "[/center]", "[b]", "[/b]", "[i]", "[/i]", "[u]", "[/u]",
        ] {
            assert!(!doc.contains(tag), "literal tag {tag} leaked into document.xml");
        }
        assert!(doc.contains(r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">My little Pony</w:t></w:r></w:p>"#));
        assert!(doc.contains(r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:rPr><w:i/></w:rPr><w:t xml:space="preserve">Inquisition</w:t></w:r></w:p>"#));
        assert!(doc.contains(r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:rPr><w:u w:val="single"/></w:rPr><w:t xml:space="preserve">Link</w:t></w:r></w:p>"#));
        assert!(doc.contains(r#"<w:p><w:r><w:t xml:space="preserve">Danach</w:t></w:r></w:p>"#));
    }

    #[test]
    fn paragraph_format_and_native_runs_merge_on_original_offsets() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.chapters.truncate(1);
        let body = "[center][b]My little Pony[/b][/center]\n\nEin Satz mit Format.".to_string();
        let first_line = body.find('\n').unwrap() + 1;
        let pony = body.find("My little Pony").unwrap();
        let satz = body.find("Satz").unwrap();
        story.chapters[0].body = body;
        story.chapters[0].formats = vec![
            crate::model::FormatRun {
                start: pony + 3,
                end: pony + 9,
                format: crate::model::RunFormat {
                    italic: true,
                    ..Default::default()
                },
            },
            crate::model::FormatRun {
                start: satz,
                end: satz + "Satz".len(),
                format: crate::model::RunFormat {
                    bold: true,
                    underline: true,
                    ..Default::default()
                },
            },
        ];
        let doc = document_text(&story);
        assert!(first_line < satz);
        assert!(doc.contains(concat!(
            r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr>"#,
            r#"<w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">My </w:t></w:r>"#,
            r#"<w:r><w:rPr><w:b/><w:i/></w:rPr><w:t xml:space="preserve">little</w:t></w:r>"#,
            r#"<w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve"> Pony</w:t></w:r></w:p>"#
        )));
        assert!(doc.contains(concat!(
            r#"<w:p><w:r><w:t xml:space="preserve">Ein </w:t></w:r>"#,
            r#"<w:r><w:rPr><w:b/><w:u w:val="single"/></w:rPr><w:t xml:space="preserve">Satz</w:t></w:r>"#,
            r#"<w:r><w:t xml:space="preserve"> mit Format.</w:t></w:r></w:p>"#
        )));
    }

    #[test]
    fn inline_italic_words_are_italic_without_leaking_tags() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.chapters.truncate(1);
        story.chapters[0].body =
            "Only [i]dinokm[/i], [i]drem[/i] and [i]lok[/i] normal.".to_string();
        story.chapters[0].formats.clear();
        let doc = document_text(&story);
        assert!(!doc.contains("[i]") && !doc.contains("[/i]"));
        let paragraph = paragraph_containing(&doc, "Only ");
        assert!(!is_centered_paragraph(paragraph));
        assert_eq!(
            paragraph_runs(paragraph),
            expected_runs(&[
                ("Only ", false, false, false),
                ("dinokm", false, true, false),
                (", ", false, false, false),
                ("drem", false, true, false),
                (" and ", false, false, false),
                ("lok", false, true, false),
                (" normal.", false, false, false),
            ])
        );
    }

    #[test]
    fn nested_and_mixed_inline_tags_combine_styles() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.chapters.truncate(1);
        story.chapters[0].body =
            "A [b]bold [i]both[/i] and[/b] [u]under[/u] [b][i][u]all[/u][/i][/b] end.".to_string();
        story.chapters[0].formats.clear();
        let doc = document_text(&story);
        for tag in ["[b]", "[/b]", "[i]", "[/i]", "[u]", "[/u]"] {
            assert!(!doc.contains(tag), "literal tag {tag} leaked");
        }
        let paragraph = paragraph_containing(&doc, "bold ");
        assert_eq!(
            paragraph_runs(paragraph),
            expected_runs(&[
                ("A ", false, false, false),
                ("bold ", true, false, false),
                ("both", true, true, false),
                (" and", true, false, false),
                (" ", false, false, false),
                ("under", false, false, true),
                (" ", false, false, false),
                ("all", true, true, true),
                (" end.", false, false, false),
            ])
        );
    }

    #[test]
    fn native_formats_merge_with_inline_tags() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.chapters.truncate(1);
        let body = "Plain [i]inline[/i] end.".to_string();
        let end = body.find(" end.").unwrap();
        let len = body.len();
        story.chapters[0].body = body;
        story.chapters[0].formats = vec![
            crate::model::FormatRun {
                start: 0,
                end,
                format: crate::model::RunFormat {
                    bold: true,
                    ..Default::default()
                },
            },
            crate::model::FormatRun {
                start: end,
                end: len,
                format: crate::model::RunFormat {
                    bold: true,
                    underline: true,
                    ..Default::default()
                },
            },
        ];
        let doc = document_text(&story);
        assert!(!doc.contains("[i]") && !doc.contains("[/i]"));
        let paragraph = paragraph_containing(&doc, "Plain ");
        assert_eq!(
            paragraph_runs(paragraph),
            expected_runs(&[
                ("Plain ", true, false, false),
                ("inline", true, true, false),
                (" end.", true, false, true),
            ])
        );
    }

    #[test]
    fn mixed_centered_and_plain_paragraphs_keep_their_alignment() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.chapters.truncate(1);
        story.chapters[0].body = "Vorher normal.\n\n[center]Mitte [b]fett[/b] und [i]kursiv[/i][/center]\n\n[center][i]dinokm[/i], [i]drem[/i] and [i]lok[/i][/center]\n\nNachher normal.".to_string();
        story.chapters[0].formats.clear();
        let doc = document_text(&story);
        let before = paragraph_containing(&doc, "Vorher normal.");
        assert!(!is_centered_paragraph(before));
        assert_eq!(
            paragraph_runs(before),
            expected_runs(&[("Vorher normal.", false, false, false)])
        );
        let middle = paragraph_containing(&doc, "Mitte ");
        assert!(is_centered_paragraph(middle));
        assert_eq!(
            paragraph_runs(middle),
            expected_runs(&[
                ("Mitte ", false, false, false),
                ("fett", true, false, false),
                (" und ", false, false, false),
                ("kursiv", false, true, false),
            ])
        );
        let quote = paragraph_containing(&doc, "dinokm");
        assert!(is_centered_paragraph(quote));
        assert_eq!(
            paragraph_runs(quote),
            expected_runs(&[
                ("dinokm", false, true, false),
                (", ", false, false, false),
                ("drem", false, true, false),
                (" and ", false, false, false),
                ("lok", false, true, false),
            ])
        );
        let after = paragraph_containing(&doc, "Nachher normal.");
        assert!(!is_centered_paragraph(after));
        assert_eq!(
            paragraph_runs(after),
            expected_runs(&[("Nachher normal.", false, false, false)])
        );
    }

    #[test]
    fn unicode_survives_in_document_and_core_properties() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.title = "Grüße & 日本語 😀".to_string();
        story.premise = "Prämisse — „Zitat“".to_string();
        story.chapters.truncate(1);
        story.chapters[0].title = "Kapitel Ω 😀".to_string();
        story.chapters[0].body = "e\u{0301} 😀 [i]العربية & עברית[/i] 𐍈".to_string();
        story.chapters[0].formats.clear();
        let doc = document_text(&story);
        assert!(doc.contains("Grüße &amp; 日本語 😀"));
        assert!(doc.contains("Prämisse — „Zitat“"));
        assert!(doc.contains("Kapitel Ω 😀"));
        assert!(doc.contains("العربية &amp; עברית"));
        let paragraph = paragraph_containing(&doc, "العربية");
        assert_eq!(
            paragraph_runs(paragraph),
            expected_runs(&[
                ("e\u{0301} 😀 ", false, false, false),
                ("العربية & עברית", false, true, false),
                (" 𐍈", false, false, false),
            ])
        );
        let core = part_text(&story, "docProps/core.xml");
        assert!(core.contains("<dc:title>Grüße &amp; 日本語 😀</dc:title>"));
    }

    #[test]
    fn contents_links_every_chapter_anchor_for_many_chapters() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        let base = story.chapters[0].clone();
        story.chapters.clear();
        for i in 0..105 {
            let mut chapter = base.clone();
            chapter.title = format!("Teil {} & <Ende> \"{}\"", i + 1, i + 1);
            chapter.body = format!("Text {}", i + 1);
            chapter.formats.clear();
            story.chapters.push(chapter);
        }
        let doc = document_text(&story);
        assert_eq!(doc.matches("<w:hyperlink w:anchor=").count(), 105);
        for i in 0..105 {
            let anchor = format!("_Toc{:04}", i + 1);
            assert_eq!(doc.matches(&format!("w:anchor=\"{anchor}\"")).count(), 1);
            assert_eq!(doc.matches(&format!("w:name=\"{anchor}\"")).count(), 1);
            let toc_text = format!(
                "{}. Teil {} &amp; &lt;Ende&gt; &quot;{}&quot;",
                i + 1,
                i + 1,
                i + 1
            );
            assert_eq!(doc.matches(&toc_text).count(), 1, "{toc_text}");
        }
    }

    #[test]
    fn empty_and_long_chapters_keep_all_text_and_native_formats() {
        let mut story = crate::model::Library::sample().stories[0].clone();
        let base = story.chapters[0].clone();
        story.chapters.clear();
        let mut empty = base.clone();
        empty.title = "Leer".to_string();
        empty.body = String::new();
        empty.formats.clear();
        story.chapters.push(empty);
        let mut blank = base.clone();
        blank.title = "Nur Raum".to_string();
        blank.body = " \n\t\n".to_string();
        blank.formats.clear();
        story.chapters.push(blank);

        let mut long_body = String::new();
        let paragraphs = 1200usize;
        let mut last_text = 0;
        for i in 0..paragraphs {
            if i > 0 {
                long_body.push_str("\n\n");
            }
            let line = format!("Absatz {i:04} mit Text.");
            if i + 1 == paragraphs {
                last_text = long_body.chars().count() + "Absatz 1199 mit ".chars().count();
            }
            long_body.push_str(&line);
        }
        let mut long = base.clone();
        long.title = "Lang".to_string();
        long.body = long_body;
        long.formats = vec![crate::model::FormatRun {
            start: last_text,
            end: last_text + "Text.".len(),
            format: crate::model::RunFormat {
                italic: true,
                ..Default::default()
            },
        }];
        story.chapters.push(long);

        let doc = document_text(&story);
        assert_eq!(doc.matches("Absatz ").count(), paragraphs);
        assert!(doc.contains("Absatz 0000 mit Text."));
        assert!(doc.contains("Absatz 1199 mit "));
        assert!(doc.contains(&format!(
            r#"<w:r><w:rPr><w:i/></w:rPr><w:t xml:space="preserve">Text.</w:t></w:r></w:p><w:sectPr>"#
        )));
        assert!(doc.contains(concat!(
            r#"<w:bookmarkStart w:id="0" w:name="_Toc0001"/>"#,
            r#"<w:r><w:t xml:space="preserve">Leer</w:t></w:r>"#,
            r#"<w:bookmarkEnd w:id="0"/></w:p>"#,
            r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#
        )));
        assert!(doc.contains(concat!(
            r#"<w:bookmarkStart w:id="1" w:name="_Toc0002"/>"#,
            r#"<w:r><w:t xml:space="preserve">Nur Raum</w:t></w:r>"#,
            r#"<w:bookmarkEnd w:id="1"/></w:p>"#,
            r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#
        )));
    }

    #[test]
    fn docx_export_creates_replaces_and_recreates_a_file() {
        let dir = std::env::temp_dir().join(format!(
            "fenstead-docx-lifecycle-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.chapters.truncate(1);
        story.chapters[0].formats.clear();
        story.title = "Erster Titel".to_string();
        story.chapters[0].body = format!("ALTER-INHALT {}", "x".repeat(20_000));

        let path = export_docx(&story, "Lebenszyklus", &dir).expect("create");
        let first = std::fs::read(&path).expect("read created");
        assert!(first.starts_with(b"PK\x03\x04"));
        assert!(first.windows(12).any(|w| w == b"ALTER-INHALT"));

        story.title = "Zweiter Titel".to_string();
        story.chapters[0].body = "NEUER-INHALT kurz".to_string();
        let path = export_docx(&story, "Lebenszyklus", &dir).expect("replace");
        let second = std::fs::read(&path).expect("read replaced");
        assert!(second.len() < first.len(), "replace must truncate the old file");
        assert!(second.starts_with(b"PK\x03\x04"));
        assert!(second.windows(12).any(|w| w == b"NEUER-INHALT"));
        assert!(!second.windows(12).any(|w| w == b"ALTER-INHALT"));
        assert_eq!(&second[second.len() - 22..second.len() - 18], b"PK\x05\x06");

        std::fs::remove_file(&path).expect("remove");
        assert!(!path.exists());
        let again = export_docx(&story, "Lebenszyklus", &dir).expect("recreate");
        assert_eq!(again, path);
        assert_eq!(std::fs::read(&path).expect("read recreated"), second);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "writes a synthetic .docx for independent external validators"]
    fn export_synthetic_fixture_for_external_validation() {
        let dir = std::env::var_os("FENSTEAD_DOCX_FIXTURE_DIR")
            .map(std::path::PathBuf::from)
            .expect("set FENSTEAD_DOCX_FIXTURE_DIR");
        let mut story = crate::model::Library::sample().stories[0].clone();
        story.title = "Prüfung & <XML> \"Titel\" 😀".to_string();
        story.premise = "Eine Prämisse mit & <Zeichen> und Ümläuten.".to_string();
        let base = story.chapters[0].clone();
        story.chapters.clear();

        let mut empty = base.clone();
        empty.title = "Leer & <still>".to_string();
        empty.body = String::new();
        empty.formats.clear();
        story.chapters.push(empty);

        let mut centered = base.clone();
        centered.title = "Zentriert".to_string();
        let centered_body = "Küste\r\n\r\n[center][b]My little Pony[/b][/center]\r\n\r\n[center][i]Inquisition[/i][/center]\r\n\r\n[center][u]Unterstrichen[/u][/center]\r\n\r\nDanach\r\n\r\n[i]dinokm[/i], [i]drem[/i] and [i]lok[/i]\r\n\r\n[center]Mitte [b]fett[/b] und [i]kursiv[/i][/center]\r\n\r\nA [b]bold [i]both[/i] and[/b] [u]under[/u] [b][i][u]all[/u][/i][/b] end.";
        let danach = centered_body
            .split("Danach")
            .next()
            .unwrap()
            .chars()
            .count();
        centered.body = centered_body.to_string();
        centered.formats = vec![crate::model::FormatRun {
            start: danach,
            end: danach + "Danach".len(),
            format: crate::model::RunFormat {
                italic: true,
                ..Default::default()
            },
        }];
        story.chapters.push(centered);

        let mut unicode = base.clone();
        unicode.title = "Unicode Ω 😀".to_string();
        unicode.body = "Grüße 😀 日本語 العربية עברית e\u{0301}\nweiche Zeile\tmit Tab\u{0001}und Steuerzeichen\u{FFFF}\n\n[center][b]Ende[/b][/center]".to_string();
        unicode.formats.clear();
        story.chapters.push(unicode);

        let mut long = base.clone();
        long.title = "Lang".to_string();
        let mut long_body = String::new();
        for i in 0..800 {
            if i > 0 {
                long_body.push_str("\n\n");
            }
            long_body.push_str(&format!("Absatz {i:04} mit etwas Text für die Prüfung."));
        }
        long.body = long_body;
        long.formats.clear();
        story.chapters.push(long);

        for i in 0..9 {
            let mut extra = base.clone();
            extra.title = format!("Teil {} & <Ende> \"{}\"", i + 1, i + 1);
            extra.body = format!("Kapitel {}, Absatz eins.\n\nAbsatz zwei.", i + 1);
            extra.formats.clear();
            story.chapters.push(extra);
        }

        let path = export_docx(&story, "Validierung", &dir).expect("export fixture");
        assert!(path.exists());
    }
}
