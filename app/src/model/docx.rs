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
    let chars_cache: Vec<Vec<char>> = story
        .chapters
        .iter()
        .map(|c| c.body.chars().collect())
        .collect();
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

        let ranges = crate::pdf::paragraph_ranges(&ch.body);
        let chars = &chars_cache[i];
        for r in ranges {
            let start = r.start;
            let end = r.end;
            let mut local: Vec<FormatRun> = Vec::new();
            for fr in &ch.formats {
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
            s.push_str("<w:p>");
            for (range, fmt) in segs {
                let seg_text: String = chars[start + range.start..start + range.end]
                    .iter()
                    .collect();
                s.push_str("<w:r>");
                if fmt.bold || fmt.italic || fmt.underline {
                    s.push_str("<w:rPr>");
                    if fmt.bold {
                        s.push_str("<w:b/>");
                    }
                    if fmt.italic {
                        s.push_str("<w:i/>");
                    }
                    if fmt.underline {
                        s.push_str("<w:u w:val=\"single\"/>");
                    }
                    s.push_str("</w:rPr>");
                }
                s.push_str("<w:t xml:space=\"preserve\">");
                s.push_str(&esc(&seg_text));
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
}
