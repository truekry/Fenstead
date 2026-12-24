//! Unit tests for the whole window.

use super::summaries::summary_queue;
use super::*;

fn prose_draft(
    action: &str,
    text: &str,
    body: &str,
    range: Option<Range<usize>>,
    source: Option<String>,
) -> Draft {
    Draft {
        action: action.to_string(),
        text: text.to_string(),
        range: range.map(|r| (r.start, r.end)),
        source,
        base_len: body.chars().count(),
        base_hash: crate::model::content_hash(body),
        stopped: false,
    }
}

#[test]
fn a_continue_draft_ends_up_as_one_new_paragraph() {
    assert_eq!(append_draft("", "  First line.  "), "First line.");
    assert_eq!(
        append_draft("The door closed.\n", "The hall was empty."),
        "The door closed.\n\nThe hall was empty."
    );
    // Never more than one blank line, however the chapter ended.
    let body = "The door closed.\n\n\n";
    let joined = append_draft(body, "The hall was empty.");
    assert_eq!(joined, "The door closed.\n\nThe hall was empty.");
    assert!(!joined.contains("\n\n\n"));
}

#[test]
fn a_rewrite_touches_only_its_passage() {
    let body = "The door closed.\n\nThe hall was empty.";
    let range = last_paragraph_range(body).expect("last paragraph");
    let source = slice_chars(body, &range).to_string();
    let draft = prose_draft(
        "rewrite",
        "The hall waited.",
        body,
        Some(range),
        Some(source),
    );
    assert_eq!(
        apply_draft(&draft, body).expect("apply the rewrite"),
        "The door closed.\n\nThe hall waited."
    );
}

#[test]
fn a_draft_refuses_a_chapter_that_moved() {
    let body = "The door closed.";
    let draft = prose_draft("continue", "The hall waited.", body, None, None);
    let changed = format!("{body} She turned.");
    let error = apply_draft(&draft, &changed).expect_err("the chapter moved");
    assert!(error.contains("changed since this draft"), "{error}");
}

#[test]
fn a_rewrite_refuses_a_passage_that_no_longer_matches() {
    let body = "The door closed.\n\nThe hall was empty.";
    let range = last_paragraph_range(body).expect("last paragraph");
    // The hash still matches, but the passage the model saw does not.
    let draft = prose_draft(
        "rewrite",
        "The hall waited.",
        body,
        Some(range),
        Some("Something else.".to_string()),
    );
    let error = apply_draft(&draft, body).expect_err("the passage moved");
    assert!(error.contains("passage changed"), "{error}");
}

#[test]
fn accepting_a_draft_writes_it_once_and_leaves_the_chat_alone() {
    let mut chapter = Library::sample().stories[0].chapters[0].clone();
    let body = chapter.body.clone();
    let chat = chapter.chat.len();
    chapter.draft = Some(prose_draft(
        "continue",
        "A new last line.",
        &body,
        None,
        None,
    ));

    // The same take-then-write order the Accept button uses.
    let taken = chapter.draft.take().expect("the draft");
    chapter.body = apply_draft(&taken, &chapter.body).expect("accept");
    assert!(
        chapter.draft.take().is_none(),
        "a second click finds nothing"
    );
    assert_eq!(chapter.body, append_draft(&body, "A new last line."));
    assert_eq!(
        chapter.chat.len(),
        chat,
        "Continue never writes to the chat"
    );
}

#[test]
fn accepting_retires_the_steering_note_and_a_failed_accept_keeps_it() {
    let mut chapter = Library::sample().stories[0].chapters[0].clone();
    chapter.steering = "Bring the storm in from the west.".to_string();
    let body = chapter.body.clone();
    let draft = prose_draft("continue", "The hail came first.", &body, None, None);

    accept_into(&mut chapter, &draft).expect("accept");
    assert!(
        chapter.steering.is_empty(),
        "the note retires with the accepted draft"
    );

    // A draft that no longer fits changes neither the chapter nor the note.
    let mut chapter = Library::sample().stories[0].chapters[0].clone();
    chapter.steering = "Bring the storm in from the west.".to_string();
    let stale = prose_draft(
        "continue",
        "The hail came first.",
        "another chapter entirely",
        None,
        None,
    );
    assert!(accept_into(&mut chapter, &stale).is_err());
    assert_eq!(chapter.steering, "Bring the storm in from the west.");
}

#[test]
fn an_elaborate_draft_replaces_its_passage_too() {
    let body = "The door closed.\n\nThe hall was empty.";
    let range = last_paragraph_range(body).expect("last paragraph");
    let source = slice_chars(body, &range).to_string();
    let draft = prose_draft(
        "elaborate",
        "The hall waited, long and dark.",
        body,
        Some(range),
        Some(source),
    );
    assert_eq!(
        apply_draft(&draft, body).expect("apply the elaboration"),
        "The door closed.\n\nThe hall waited, long and dark."
    );
}

#[test]
fn lore_facts_are_appended_without_losing_the_old_text() {
    let mut entry = Library::sample().stories[0].lore[0].clone();
    entry.description = "Old.".into();
    ai::merge_lore_fields(&mut entry, "New.", "", "");
    assert_eq!(entry.description, "Old.\n\nNew.");
}

#[test]
fn clearing_a_chat_drops_messages_and_memory() {
    let mut chapter = Library::sample().stories[0].chapters[1].clone();
    chapter.chat = vec![ChatMessage {
        role: "user".to_string(),
        text: "What should Wren do?".to_string(),
        demo: false,
    }];
    chapter.chat_summary = "Earlier turns, condensed.".to_string();
    clear_chapter_chat(&mut chapter);
    assert!(chapter.chat.is_empty());
    assert!(chapter.chat_summary.is_empty());
    assert!(
        !chapter.body.is_empty(),
        "clearing the chat must leave the chapter text alone"
    );
}

#[test]
fn a_blank_brainstorm_field_sends_nothing() {
    assert_eq!(brainstorm_send_text("   "), None);
    assert_eq!(
        brainstorm_send_text("  What should Wren do? "),
        Some("What should Wren do?".to_string())
    );
}

#[test]
fn the_demo_writer_streams_in_pieces() {
    let text = "One two three. Four five six.\n\nSeven eight nine ten.";
    let (rx, _cancel) = start_demo_stream(text.to_string());
    let mut out = String::new();
    let mut pieces = 0;
    let mut done = false;
    while !done {
        match rx.recv_timeout(Duration::from_secs(5)).expect("an event") {
            StreamEvent::Delta(delta) => {
                pieces += 1;
                out.push_str(&delta);
            }
            StreamEvent::Done { .. } => done = true,
            StreamEvent::Failed(error) => panic!("{error}"),
            StreamEvent::Progress { .. } => {}
        }
    }
    assert_eq!(out, text, "the pieces must add up to the whole reply");
    assert!(pieces > 1, "the demo reply must grow in several pieces");
}

#[test]
fn a_stream_folds_into_one_reply() {
    let mut fold = StreamFold::default();
    assert!(!fold.fold(StreamEvent::Delta("Hel".to_string())));
    assert!(!fold.fold(StreamEvent::Delta("lo".to_string())));
    assert!(!fold.fold(StreamEvent::Delta(" world".to_string())));
    assert_eq!(fold.text, "Hello world");
    assert!(!fold.done);
    assert!(!fold.fold(StreamEvent::Progress { done: 2, total: 5 }));
    assert_eq!(fold.progress, Some((2, 5)));

    assert!(fold.fold(StreamEvent::Done { truncated: false }));
    assert!(fold.done);
    assert_eq!(fold.text, "Hello world");

    // A second end marker must not append anything or reset the text.
    assert!(fold.fold(StreamEvent::Done { truncated: true }));
    assert_eq!(fold.text, "Hello world");
}

#[test]
fn a_failed_stream_keeps_what_arrived() {
    let mut fold = StreamFold::default();
    fold.fold(StreamEvent::Delta("First.".to_string()));
    assert!(fold.fold(StreamEvent::Failed("the stream broke".to_string())));
    assert_eq!(fold.text, "First.");
    assert_eq!(fold.error.as_deref(), Some("the stream broke"));
    assert!(fold.done);
}

#[test]
fn the_lamp_turns_green_only_for_a_named_model() {
    let note = "Connected (HTTP 200). 1 model is listed.".to_string();
    let listed = vec!["mock-model".to_string()];

    // A good answer with a model: green, with the window it reported.
    assert_eq!(
        judge_probe((true, note.clone()), &listed, None, "mock-model", 8192),
        Probe::Online {
            model: "mock-model".to_string(),
            context: Some(8192),
            note: note.clone(),
        }
    );

    // The configured name is not in the list: the listed one is the truth.
    assert_eq!(
        judge_probe((true, note.clone()), &listed, None, "typed-by-hand", 0),
        Probe::Online {
            model: "mock-model".to_string(),
            context: None,
            note: note.clone(),
        }
    );

    // Reached, but no model: red. This is the case the person asked about.
    match judge_probe((true, note.clone()), &[], None, "mock-model", 8192) {
        Probe::Offline(why) => assert!(why.contains("named no model"), "{why}"),
        other => panic!("expected offline, got {other:?}"),
    }

    // The model list itself failed: red, and the reason is kept.
    match judge_probe(
        (true, note.clone()),
        &[],
        Some("This endpoint does not list its models"),
        "mock-model",
        8192,
    ) {
        Probe::Offline(why) => {
            assert!(why.contains("does not list its models"), "{why}")
        }
        other => panic!("expected offline, got {other:?}"),
    }

    // The test itself failed: red with its own sentence.
    match judge_probe(
        (false, "Could not reach the endpoint.".to_string()),
        &listed,
        None,
        "mock-model",
        8192,
    ) {
        Probe::Offline(why) => assert_eq!(why, "Could not reach the endpoint."),
        other => panic!("expected offline, got {other:?}"),
    }
}

#[test]
fn the_lamp_hint_names_the_endpoint_the_model_and_the_window() {
    let online = Probe::Online {
        model: "local-model".to_string(),
        context: Some(32768),
        note: "Connected (HTTP 200). 1 model is listed.".to_string(),
    };
    let hint = online.hint("192.168.10.20:5001/v1", false);
    assert!(hint.contains("Endpoint online"), "{hint}");
    assert!(hint.contains("192.168.10.20:5001/v1"), "{hint}");
    assert!(hint.contains("local-model"), "{hint}");
    assert!(hint.contains("32768 tokens"), "{hint}");
    assert!(hint.contains("Click to check again"), "{hint}");

    let offline = Probe::Offline("Could not reach the endpoint.".to_string());
    let hint = offline.hint("127.0.0.1:5099/v1", false);
    assert!(hint.contains("Endpoint offline"), "{hint}");
    assert!(hint.contains("Could not reach the endpoint."), "{hint}");

    // No endpoint at all: the demo writer, and where to change that.
    let hint = Probe::Idle.hint("https://api.openai.com/v1", true);
    assert!(hint.contains("demo writer"), "{hint}");
    assert!(hint.contains("Click to open settings"), "{hint}");

    // A screenshot state with no real answer stays quiet about details.
    assert!(Probe::Checking
        .hint("", false)
        .contains("Asking the endpoint"));
}

#[test]
fn an_export_notices_files_that_are_already_there() {
    let story = Library::sample().stories[0].clone();
    let dir = std::env::temp_dir().join(format!("folio-existing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("folder");

    let pdf = export_targets(&story, "Draft", &dir, ExportKind::Pdf);
    assert_eq!(pdf.len(), 1);
    assert_eq!(pdf[0].file_name().unwrap(), "Draft.pdf");
    assert!(existing_names(&pdf).is_empty(), "nothing written yet");

    let chapters = export_targets(&story, "Draft", &dir, ExportKind::Chapters);
    assert_eq!(chapters.len(), story.chapters.len());
    assert_eq!(
        chapters[1].file_name().unwrap(),
        "Draft_02_A House With No Door.txt"
    );
    assert!(existing_names(&chapters).is_empty());

    // A file left from an earlier export is spotted before anything runs.
    std::fs::write(&pdf[0], b"old pdf").expect("write a file");
    std::fs::write(&chapters[2], b"old chapter").expect("write a file");
    assert_eq!(existing_names(&pdf), vec!["Draft.pdf".to_string()]);
    assert_eq!(
        existing_names(&chapters),
        vec!["Draft_03_Salt in the Wiring.txt".to_string()]
    );

    // Another name touches nothing, and a folder counts only files.
    assert!(existing_names(&export_targets(
        &story,
        "Draft 2",
        &dir,
        ExportKind::Chapters
    ))
    .is_empty());
    std::fs::create_dir_all(&chapters[0]).expect("a folder with the file's name");
    assert!(
        existing_names(&chapters).len() == 1,
        "a folder is not a file"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn char_ranges_are_unicode_safe() {
    let text = "Mira walked to the harbour.\n\nThe bell rang — once.";
    let range = last_paragraph_range(text).expect("last paragraph");
    assert_eq!(slice_chars(text, &range), "The bell rang — once.");
    let replaced = replace_char_range(text, &range, "The bell answered.");
    assert!(replaced.ends_with("The bell answered."));
    assert!(replaced.starts_with("Mira walked"));
}

#[test]
fn empty_chapter_has_no_range() {
    assert!(last_paragraph_range("   \n\n  ").is_none());
}

#[test]
fn find_ignores_case_and_is_unicode_safe() {
    let text = "Mira met the Keeper. The keeper carried a lantern — and MIRA followed.";
    let ranges = find_char_ranges(text, "keeper", false);
    assert_eq!(ranges.len(), 2);
    assert_eq!(ranges[0], 13..19);
    assert_eq!(slice_chars(text, &ranges[1]), "keeper");

    let exact = find_char_ranges(text, "Mira", true);
    assert_eq!(exact.len(), 1);
    assert_eq!(slice_chars(text, &exact[0]), "Mira");
}

#[test]
fn whole_word_find_skips_substrings_and_keeps_contractions() {
    let text = "Mira miracle MIRA don't don Grüße grüßen";
    let mira = find_char_ranges_opts(text, "Mira", false, true);
    assert_eq!(mira.len(), 2);
    let don = find_char_ranges_opts(text, "don", false, true);
    assert_eq!(don.len(), 1);
    let grusse = find_char_ranges_opts(text, "Grüße", true, true);
    assert_eq!(grusse.len(), 1);
}

#[test]
fn whole_word_replace_leaves_substrings_alone() {
    let (replaced, count) = replace_all_in_text_opts("Mira miracle MIRA", "mira", "x", false, true);
    assert_eq!(count, 2);
    assert_eq!(replaced, "x miracle x");
}

#[test]
fn the_next_match_after_a_replacement_wraps_around() {
    assert_eq!(next_range_after(&[2..4, 10..12], 5), Some(1));
    let only_one: Vec<Range<usize>> = std::iter::once(2..4).collect();
    assert_eq!(next_range_after(&only_one, 5), Some(0));
    assert_eq!(next_range_after(&[], 5), None);
}
#[test]
fn replacing_every_match_keeps_the_words_around_them() {
    let text = "The door was red. Another door, then a third Door.";
    let (replaced, count) = replace_all_in_text(text, "door", "gate", false);
    assert_eq!(count, 3);
    assert_eq!(
        replaced,
        "The gate was red. Another gate, then a third gate."
    );

    let (deleted, count) = replace_all_in_text("one two one one", "one ", "", true);
    assert_eq!(count, 2);
    assert_eq!(deleted, "two one");
}

#[test]
fn the_desk_says_what_the_ai_can_see() {
    let both = context_caption(7, 3);
    assert!(
        both.contains("story so far (7 chapters)"),
        "caption was {both:?}"
    );
    assert!(
        both.contains("the last 3 summaries"),
        "caption was {both:?}"
    );

    let recap_only = context_caption(2, 0);
    assert!(recap_only.contains("story so far (2 chapters)"));
    assert!(!recap_only.contains("the last"));

    assert!(context_caption(0, 0).contains("No earlier chapter"));
}

#[test]
fn the_desk_says_how_full_the_chapter_conversation_is() {
    let line = conversation_line(1_200, 32_768);
    assert!(line.contains("1200 of 32768 tokens"), "line was {line:?}");
    assert!(
        line.contains("27852"),
        "the 85% mark must be named: {line:?}"
    );
    assert!(line.contains("85%"));
}

#[test]
fn the_settings_note_is_short_and_only_when_needed() {
    // No address: the top-level note explains the demo writer.
    let empty = AiSettings {
        base_url: String::new(),
        ..Default::default()
    };
    assert!(endpoint_note(&empty).is_empty());

    // A cloud service without a key is the only case that asks for one.
    let cloud = AiSettings {
        base_url: "https://api.openai.com/v1".to_string(),
        ..Default::default()
    };
    assert!(
        endpoint_note(&cloud).contains("API key"),
        "{:?}",
        endpoint_note(&cloud)
    );

    // A server on the home network needs no explanatory sentence.
    let lan = AiSettings {
        base_url: "192.168.10.20:5001/v1".to_string(),
        ..Default::default()
    };
    assert!(endpoint_note(&lan).is_empty());

    // An https leftover is downgraded for the home network and said so.
    let tls = AiSettings {
        base_url: "https://192.168.10.20:5001/v1".to_string(),
        ..Default::default()
    };
    assert!(
        endpoint_note(&tls).contains("Plain HTTP"),
        "{:?}",
        endpoint_note(&tls)
    );

    // With a key the same address is simply used.
    let keyed = AiSettings {
        base_url: "https://api.openai.com/v1".to_string(),
        api_key: "sk-test".to_string(),
        ..Default::default()
    };
    assert!(endpoint_note(&keyed).is_empty());
}

#[test]
fn the_settings_name_the_context_window() {
    assert!(context_line(0).contains("not reported"));
    let known = context_line(8192);
    assert!(known.contains("8192 tokens"), "line was {known:?}");
}

#[test]
fn a_summary_press_covers_the_missing_older_chapters_first() {
    let mut story = crate::model::Library::sample().stories[0].clone();
    story.chapters[0].summary.clear();
    story.chapters[1].summary.clear();
    let ids = summary_queue(&story, 2, 1);
    assert_eq!(
        ids,
        vec![
            story.chapters[0].key.clone(),
            story.chapters[1].key.clone(),
            story.chapters[2].key.clone()
        ]
    );

    // With every older summary in place, only the open chapter is left.
    let library = crate::model::Library::sample();
    let story = &library.stories[0];
    let ids = summary_queue(story, 2, 2);
    assert_eq!(ids, vec![story.chapters[2].key.clone()]);
}

#[test]
fn paragraphs_are_split_at_blank_lines_and_trimmed() {
    let body = "  First line.\nStill first.\n\nSecond paragraph.\n\n\nThird.  ";
    let ranges = paragraph_ranges(body);
    assert_eq!(ranges.len(), 3);
    let texts: Vec<String> = ranges
        .iter()
        .map(|range| slice_chars(body, range).to_string())
        .collect();
    assert_eq!(
        texts,
        vec!["First line.\nStill first.", "Second paragraph.", "Third."]
    );
    assert!(paragraph_ranges("   \n\n  ").is_empty());
}

#[test]
fn stepping_through_matches_wraps_around() {
    assert_eq!(step_find_hit(None, 3, true), Some(0));
    assert_eq!(step_find_hit(Some(0), 3, true), Some(1));
    assert_eq!(step_find_hit(Some(2), 3, true), Some(0));
    assert_eq!(step_find_hit(None, 3, false), Some(2));
    assert_eq!(step_find_hit(Some(0), 3, false), Some(2));
    assert_eq!(step_find_hit(Some(1), 0, true), None);
}

/// The top-bar buttons behave like a radio group with an off switch: the same
/// view again closes the panel, another view replaces it.
#[test]
fn a_panel_button_toggles_only_its_own_view() {
    assert_eq!(next_tab(true, Tab::Ai, Tab::Ai), (false, Tab::Ai));
    assert_eq!(next_tab(true, Tab::Find, Tab::Ai), (true, Tab::Ai));
    assert_eq!(next_tab(false, Tab::Find, Tab::Find), (true, Tab::Find));
    // Asking for a view that is not open only ever opens it.
    assert_eq!(next_tab(false, Tab::Ai, Tab::Ai), (true, Tab::Ai));
}

/// A lore card has to accept a right-click, or its context menu (edit, pin,
/// delete) can never open. Drawing it head-lessly and clicking with the
/// secondary button is the only honest way to check that.
#[test]
fn a_lore_card_answers_a_right_click() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

    let entry = crate::model::Library::sample().stories[0].lore[0].clone();
    let ctx = egui::Context::default();
    // The card draws in the app's serif family, which only `install` binds.
    crate::theme::install(&ctx, crate::theme::Look::Paper, None);
    let mut response = None;

    let mut draw = |events: Vec<Event>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 700.0))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                response = Some(lore_card(ui, &entry, None, false));
            });
        });
    };

    let at = Pos2::new(120.0, 40.0);
    draw(vec![Event::PointerMoved(at)]);
    draw(vec![Event::PointerButton {
        pos: at,
        button: PointerButton::Secondary,
        pressed: true,
        modifiers: Modifiers::default(),
    }]);
    draw(vec![Event::PointerButton {
        pos: at,
        button: PointerButton::Secondary,
        pressed: false,
        modifiers: Modifiers::default(),
    }]);

    let response = response.expect("the card was drawn");
    assert!(
        response.secondary_clicked(),
        "the lore card must sense the right mouse button so its menu can open"
    );
}

#[test]
fn opening_a_filtered_lore_card_keeps_the_entire_description() {
    let mut app = test_app(Library::sample());
    let mut entry = app.library.stories[app.active_story].lore[0].clone();
    entry.name = "Keeper of the harbour".into();
    entry.description = "A very long paragraph.\n\n".repeat(100);
    app.library.stories[app.active_story].lore = vec![entry.clone()];
    app.lore_filter = "All".into();
    app.lore_search = "harbour".into();
    let ctx = egui::Context::default();
    theme::install(&ctx, theme::Look::Paper, None);
    let mut draw = |events| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(1040.0, 680.0))),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| app.ui_lorebook_page(ctx))
    };
    let frame = draw(vec![]);
    let pos = frame.shapes.iter().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == entry.name => Some(t.pos + Vec2::splat(5.0)),
        _ => None,
    }).expect("visible lore title");
    draw(vec![egui::Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        draw(vec![egui::Event::PointerButton {
            pos, button: PointerButton::Primary, pressed, modifiers: Default::default(),
        }]);
    }
    let editor = app.lore_editor.expect("a primary click opens the entry");
    assert_eq!(editor.entry_id.as_ref(), Some(&entry.key));
    assert_eq!(editor.description, entry.description);
}

/// The chapter editor must survive a right click on marked words: egui
/// treats the press like a new click and collapses the selection, which is
/// exactly what hid the selection and the menu.
#[test]
fn a_right_click_keeps_the_text_selection_and_opens_the_menu() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
    use std::cell::{Cell, RefCell};

    fn press(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::default(),
        }
    }

    let ctx = egui::Context::default();
    crate::theme::install(&ctx, crate::theme::Look::Paper, None);
    let mut text = "The tide came back at dawn.".to_string();
    let id = Id::new("test-editor");
    let kept: RefCell<Option<Range<usize>>> = RefCell::new(None);
    let menu_opened = Cell::new(false);
    let cursor_after: RefCell<Option<egui::text::CCursorRange>> = RefCell::new(None);

    let mut draw = |events: Vec<Event>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let had_focus = ui.memory(|memory| memory.has_focus(id));
                let output = egui::TextEdit::multiline(&mut text)
                    .id(id)
                    .font(egui::FontId::proportional(16.0))
                    .desired_width(400.0)
                    .show(ui);
                {
                    let mut selection = kept.borrow_mut();
                    let secondary = keep_selection_on_secondary(ui, id, had_focus, &mut selection);
                    if output.response.has_focus() && !secondary {
                        if let Some(cursor) = output.cursor_range {
                            *selection = Some(cursor.as_sorted_char_range());
                        }
                    }
                }
                if kept
                    .borrow()
                    .as_ref()
                    .is_some_and(|range| range.start < range.end)
                {
                    output.response.context_menu(|ui| {
                        menu_opened.set(true);
                        if ui.button("Rewrite").clicked() {
                            ui.close();
                        }
                    });
                }
                *cursor_after.borrow_mut() = output.cursor_range;
            });
        });
    };

    // Focus the page and drag across the first words.
    let start = Pos2::new(12.0, 16.0);
    let end = Pos2::new(140.0, 16.0);
    draw(vec![Event::PointerMoved(start)]);
    draw(vec![press(start, PointerButton::Primary, true)]);
    draw(vec![Event::PointerMoved(end)]);
    draw(vec![Event::PointerMoved(end)]);
    draw(vec![press(end, PointerButton::Primary, false)]);
    draw(vec![]);

    let marked = kept.borrow().clone().expect("a selection");
    assert!(marked.start < marked.end, "the drag must select words");

    // Right click on the marked words: press, release, settle.
    draw(vec![Event::PointerMoved(end)]);
    draw(vec![press(end, PointerButton::Secondary, true)]);
    draw(vec![press(end, PointerButton::Secondary, false)]);
    draw(vec![]);

    assert_eq!(
        *kept.borrow(),
        Some(marked),
        "the marked words must survive the right click"
    );
    assert!(
        menu_opened.get(),
        "the context menu must open on the marked words"
    );
    assert!(
        cursor_after
            .borrow()
            .is_some_and(|range| range.primary.index != range.secondary.index),
        "the highlight must still be visible"
    );
}

#[test]
fn a_rewrite_that_only_repeats_the_passage_is_recognised() {
    let source = "The sea was very beautiful, and the light on it was gold.";
    assert_eq!(echo_similarity(source, source), 1.0);
    assert!(
        echo_similarity(
            "the sea was very beautiful and the light on it was gold",
            source
        ) > 0.95,
        "case and punctuation do not make a rewrite"
    );
    assert!(
        echo_similarity(
            "Gold light lay across the water; the sea itself was lovely.",
            source
        ) < 0.5,
        "a real rewrite keeps some nouns, not the wording"
    );
    assert_eq!(echo_similarity("", ""), 0.0);
}

#[test]
fn proofreading_changes_only_the_corrected_spans() {
    let body = "Mira sat down.\n\nShe begun to drew it again.\n\nShe did not made it beautiful.";
    let ranges = paragraph_ranges(body);
    assert_eq!(ranges.len(), 3);
    let second = slice_chars(body, &ranges[1]).to_string();
    let third = slice_chars(body, &ranges[2]).to_string();
    let corrections = vec![
        (ranges[1].clone(), "She began to draw it again.".to_string()),
        (
            ranges[2].clone(),
            "She did not make it beautiful.".to_string(),
        ),
    ];
    let fixed = apply_corrections(body, &corrections);
    assert!(fixed.contains("She began to draw it again."));
    assert!(fixed.contains("She did not make it beautiful."));
    assert!(!fixed.contains("begun"));
    assert!(!fixed.contains("did not made"));
    // Everything outside the two paragraphs is byte-identical.
    assert!(fixed.starts_with("Mira sat down.\n\n"));
    assert_eq!(
        fixed,
        "Mira sat down.\n\nShe began to draw it again.\n\nShe did not make it beautiful."
    );
    assert_ne!(second, "She began to draw it again.");
    assert_ne!(third, "She did not make it beautiful.");

    // A stale range is clamped, not fatal.
    let clamped = apply_corrections("short", &[(3..99, "er".to_string())]);
    assert_eq!(clamped, "shoer");
}

#[test]
fn an_elaborate_draft_uses_the_marked_paragraph_not_the_last_one() {
    let body = "Opening line.\n\nThis middle paragraph is the one marked.\n\nClosing line.";
    let ranges = paragraph_ranges(body);
    let marked = ranges[1].clone();
    let source = slice_chars(body, &marked).to_string();
    let draft = prose_draft(
        "elaborate",
        "This middle paragraph is the one marked, now with more weather and a chair.",
        body,
        Some(marked),
        Some(source),
    );
    let result = apply_draft(&draft, body).expect("apply the elaboration");
    assert!(result.starts_with("Opening line.\n\nThis middle paragraph"));
    assert!(result.ends_with("\n\nClosing line."));
    assert_eq!(result.matches("Closing line.").count(), 1);
}

#[test]
fn the_side_panel_never_squeezes_the_editor_away() {
    // At the smallest window a full-width panel would leave no page at all.
    let (min, max) = desk_width_range(1040.0);
    assert_eq!(min, 320.0);
    assert!(max <= 360.0, "1040 px leaves about 354 px: {max}");
    assert!(max >= 320.0);
    assert_eq!(
        LIBRARY_WIDTH + max + 420.0,
        1040.0,
        "the editor keeps its 420 px column"
    );

    // A wide window allows the full 640 px the panel was designed for.
    assert_eq!(desk_width_range(1440.0), (320.0, 640.0));
    assert_eq!(desk_width_range(2560.0), (320.0, 640.0));

    // A window below the design minimum still offers a usable panel.
    let (min, max) = desk_width_range(900.0);
    assert_eq!(min, 320.0);
    assert_eq!(max, 320.0);
}

/// The full proofread of chapter 3 against a real endpoint. The two seeded
/// mistakes must be fixed and no name may be invented; a handful of other
/// small fixes is allowed, a rewrite is not.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_proofread_of_chapter_three_changes_only_the_seeded_errors() {
    let Ok(base_url) = std::env::var("FOLIO_LAN_URL") else {
        panic!("set FOLIO_LAN_URL to an OpenAI-compatible endpoint");
    };
    let settings = AiSettings {
        base_url,
        api_key: std::env::var("FOLIO_LAN_API_KEY").unwrap_or_default(),
        model: std::env::var("FOLIO_LAN_MODEL").unwrap_or_default(),
        ..Default::default()
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bench_chapter_3.txt");
    let Ok(body) = std::fs::read_to_string(&path) else {
        eprintln!("skipped: local fixture tests/bench_chapter_3.txt is not in the repo");
        return;
    };
    let ranges = paragraph_ranges(&body);
    assert!(ranges.len() > 30, "the fixture is one long chapter");
    let cancel = AtomicBool::new(false);
    let started = Instant::now();
    let mut corrections = Vec::new();
    for range in &ranges {
        let original = slice_chars(&body, range).to_string();
        let corrected = ai::proofread_paragraph(&settings, &original, &cancel).expect("proofread");
        let corrected = corrected.trim().to_string();
        if !corrected.is_empty() && corrected != original {
            corrections.push((range.clone(), corrected));
        }
    }
    println!(
        "{} of {} paragraphs changed in {:.1}s",
        corrections.len(),
        ranges.len(),
        started.elapsed().as_secs_f32()
    );
    for (_, text) in &corrections {
        println!("CHANGED: {text}");
    }
    let fixed = apply_corrections(&body, &corrections);
    assert!(!fixed.contains("begun, slowly and carefully, to drew"));
    assert!(!fixed.contains("did not made"));
    assert!(
        fixed.contains("began, slowly and carefully, to draw"),
        "the first seeded mistake was not corrected"
    );
    assert!(
        corrections.len() <= 5,
        "the proofread must stay a correction, not a rewrite: {} paragraphs changed",
        corrections.len()
    );
    for invented in ["software office", "Cary", "amaryllis", "cutout"] {
        assert!(
            !fixed.contains(invented),
            "the proofreader invented “{invented}”"
        );
    }
}

#[test]
fn notices_stay_readable_on_a_narrow_window() {
    // The normal window is 1040 px at its narrowest; the notice may use a
    // comfortable column but must leave the edges alone.
    let width = toast_width(1040.0);
    assert!(width >= 320.0, "the text column must not collapse: {width}");
    assert!(
        width <= 620.0,
        "the notice must not grow with its text: {width}"
    );

    for screen in [360.0, 640.0, 1040.0, 1440.0, 2560.0] {
        let width = toast_width(screen);
        assert!(width > 0.0, "screen {screen}");
        assert!(
            width <= screen - 24.0,
            "toast {width} does not fit a {screen} px window"
        );
    }
}

#[test]
fn confirmations_fit_the_window_they_open_in() {
    let width = confirm_width(1040.0);
    assert!(width >= 320.0, "the dialog text must have room: {width}");
    assert!(width <= 460.0, "the dialog must not become a page: {width}");

    for screen in [360.0, 640.0, 1040.0, 1440.0, 2560.0] {
        let width = confirm_width(screen);
        assert!(width > 0.0, "screen {screen}");
        assert!(
            width <= screen - 40.0,
            "dialog {width} does not fit a {screen} px window"
        );
    }
}

fn chat_line(role: &str, text: &str) -> ChatMessage {
    ChatMessage {
        role: role.to_string(),
        text: text.to_string(),
        demo: false,
    }
}

#[test]
fn the_bin_removes_exactly_one_entry_at_a_time() {
    let mut chapter = Library::sample().stories[0].chapters[1].clone();
    chapter.chat = vec![
        chat_line("user", "First question."),
        chat_line("assistant", "First answer."),
        chat_line("note", "A quiet note."),
    ];
    assert!(
        !removable_last(&chapter, false),
        "a system note has nothing to undo"
    );

    chapter.chat.pop();
    assert!(removable_last(&chapter, false));
    assert_eq!(
        pop_last_message(&mut chapter).map(|message| message.text),
        Some("First answer.".to_string()),
        "the answer goes first, not the whole turn"
    );
    assert_eq!(chapter.chat.len(), 1);
    assert_eq!(
        pop_last_message(&mut chapter).map(|message| message.text),
        Some("First question.".to_string())
    );
    assert!(chapter.chat.is_empty());
    assert!(pop_last_message(&mut chapter).is_none());
    assert!(!removable_last(&chapter, false), "an empty chat has no bin");
}

#[test]
fn the_bin_is_hidden_while_a_job_is_running() {
    let mut chapter = Library::sample().stories[0].chapters[1].clone();
    chapter.chat = vec![chat_line("user", "What should Wren do?")];
    assert!(removable_last(&chapter, false));
    assert!(
        !removable_last(&chapter, true),
        "a running answer is not part of the history yet"
    );
}

/// The layout block senses dragging only, so the double-click is read from the
/// pointer. Drawing the card head-lessly and clicking twice is the only honest
/// way to check that the block really switches off.
#[test]
fn a_double_click_switches_a_prompt_block_off() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

    let ctx = egui::Context::default();
    crate::theme::install(&ctx, crate::theme::Look::Paper, None);
    let mut order: Vec<String> = Vec::new();
    let mut disabled: Vec<String> = Vec::new();

    let draw = |events: Vec<Event>, order: &mut Vec<String>, disabled: &mut Vec<String>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 700.0))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                prompt_layout_card(ui, LayoutKind::Writing, order, disabled, None);
            });
        });
    };
    let click = |at: Pos2, pressed: bool| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::default(),
    };

    draw(Vec::new(), &mut order, &mut disabled);
    let id = egui::Id::new(("prompt-block", "writing", "lorebook"));
    let at = ctx
        .read_response(id)
        .expect("the lorebook block was drawn")
        .rect
        .center();

    for _ in 0..2 {
        draw(vec![Event::PointerMoved(at)], &mut order, &mut disabled);
        draw(vec![click(at, true)], &mut order, &mut disabled);
        draw(vec![click(at, false)], &mut order, &mut disabled);
    }

    assert_eq!(
        disabled,
        vec!["lorebook".to_string()],
        "a double-click must switch the block off"
    );
    assert!(order.is_empty(), "switching a block off is not a reorder");
}

#[test]
fn the_neighbours_around_a_passage_are_read() {
    let body = "First.\n\nSecond.\n\nThird.\n\nFourth.";
    let ranges = paragraph_ranges(body);

    let (before, after) = neighbour_paragraphs(body, &ranges[1]);
    assert_eq!(before.as_deref(), Some("First."));
    assert_eq!(after.as_deref(), Some("Third."));

    let (before, after) = neighbour_paragraphs(body, &ranges[0]);
    assert!(
        before.is_none(),
        "the first paragraph has nothing before it"
    );
    assert_eq!(after.as_deref(), Some("Second."));

    let (before, after) = neighbour_paragraphs(body, &ranges[3]);
    assert_eq!(before.as_deref(), Some("Third."));
    assert!(after.is_none(), "the last paragraph has nothing after it");

    // A selection across two paragraphs skips both of them.
    let across = ranges[1].start..ranges[2].end;
    let (before, after) = neighbour_paragraphs(body, &across);
    assert_eq!(before.as_deref(), Some("First."));
    assert_eq!(after.as_deref(), Some("Fourth."));
}

#[test]
fn a_very_long_neighbour_is_shortened() {
    let body = format!("{}\n\nEnd.", "word ".repeat(300));
    let ranges = paragraph_ranges(&body);
    let (before, _) = neighbour_paragraphs(&body, &ranges[1]);
    let before = before.expect("a neighbour");
    assert!(before.chars().count() <= 601, "{}", before.chars().count());
    assert!(before.ends_with('…'));
}

#[test]
fn accepting_a_rewrite_keeps_the_steering_note() {
    let mut chapter = Library::sample().stories[0].chapters[1].clone();
    chapter.steering = "Bring the storm in from the west.".to_string();
    let body = chapter.body.clone();
    let range = last_paragraph_range(&body).expect("last paragraph");
    let source = slice_chars(&body, &range).to_string();
    let draft = prose_draft(
        "rewrite",
        "A new last paragraph.",
        &body,
        Some(range),
        Some(source),
    );

    let mut rewritten = chapter.clone();
    accept_into(&mut rewritten, &draft).expect("accept the rewrite");
    assert_eq!(
        rewritten.steering, "Bring the storm in from the west.",
        "a rewrite must not use up the note for the next continuation"
    );

    // A continuation does use the note up.
    let continuation = prose_draft("continue", "More prose.", &body, None, None);
    accept_into(&mut chapter, &continuation).expect("accept the continuation");
    assert!(chapter.steering.is_empty());
}

#[test]
fn a_draft_that_hands_back_a_neighbour_is_noticed() {
    let before =
        "The harbour wall had been patched in her absence with stones of a different grey.";
    let echoed =
        "The harbour wall had been patched in her absence with stones, and the paint was new.";
    assert!(draft_repeats_neighbour(echoed, Some(before), None));
    assert!(!draft_repeats_neighbour(
        "She walked to the quay.",
        Some(before),
        None
    ));
    // A short neighbour is not proof of an echo.
    assert!(!draft_repeats_neighbour(
        "Short line.",
        Some("Short line."),
        None
    ));
}

/// The two cards share block names, so their drag ids must differ; otherwise a
/// double-click in one layout switches the other one off.
#[test]
fn the_two_layout_cards_keep_their_own_switches() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

    let ctx = egui::Context::default();
    crate::theme::install(&ctx, crate::theme::Look::Paper, None);
    let mut order: Vec<String> = Vec::new();
    let mut disabled: Vec<String> = Vec::new();
    let mut chat_order: Vec<String> = Vec::new();
    let mut chat_disabled: Vec<String> = Vec::new();

    let draw = |events: Vec<Event>,
                order: &mut Vec<String>,
                disabled: &mut Vec<String>,
                chat_order: &mut Vec<String>,
                chat_disabled: &mut Vec<String>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 1400.0))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                prompt_layout_card(ui, LayoutKind::Writing, order, disabled, None);
                prompt_layout_card(ui, LayoutKind::Chat, chat_order, chat_disabled, None);
            });
        });
    };

    draw(
        Vec::new(),
        &mut order,
        &mut disabled,
        &mut chat_order,
        &mut chat_disabled,
    );
    let id = egui::Id::new(("prompt-block", "chat", "lorebook"));
    let at = ctx
        .read_response(id)
        .expect("the chat's lorebook block was drawn")
        .rect
        .center();
    let click = |pressed: bool| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::default(),
    };
    for _ in 0..2 {
        draw(
            vec![Event::PointerMoved(at)],
            &mut order,
            &mut disabled,
            &mut chat_order,
            &mut chat_disabled,
        );
        draw(
            vec![click(true)],
            &mut order,
            &mut disabled,
            &mut chat_order,
            &mut chat_disabled,
        );
        draw(
            vec![click(false)],
            &mut order,
            &mut disabled,
            &mut chat_order,
            &mut chat_disabled,
        );
    }

    assert_eq!(chat_disabled, vec!["lorebook".to_string()]);
    assert!(
        disabled.is_empty(),
        "the writing layout must stay untouched"
    );
}

#[test]
fn the_bin_survives_a_restart() {
    let dir = std::env::temp_dir().join(format!("folio-bin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("bin folder");

    let mut library = Library::sample();
    let mut story = library.stories.remove(0);
    let chapter = story.chapters.remove(0);
    let trash = vec![TrashItem::Chapter {
        id: 7,
        story_id: story.key.clone(),
        story_title: story.title.clone(),
        index: 0,
        chapter,
        deleted_at: crate::model::now_millis(),
    }];
    super::stories::save_trash(&dir, &trash).expect("save the bin");

    let loaded = super::stories::load_trash(&dir, &library);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(loaded.items.len(), 1);
    assert_eq!(loaded.items[0].id(), 7);
    assert_eq!(loaded.items[0].title(), trash[0].title());
    assert_eq!(loaded.items[0].story_id(), trash[0].story_id());

    // An emptied bin stays empty after a restart.
    super::stories::save_trash(&dir, &[]).expect("empty the bin");
    let loaded = super::stories::load_trash(&dir, &library);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert!(loaded.items.is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

fn bin_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "folio-trash-save-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("bin folder");
    dir
}

fn trashed_story(story: &Story, id: u64) -> TrashItem {
    TrashItem::Story {
        id,
        index: 0,
        story: story.clone(),
        deleted_at: crate::model::now_millis(),
    }
}

#[test]
fn emptying_the_bin_removes_only_unused_covers_after_it_is_saved() {
    let dir = bin_dir("empty-covers");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let full = Library::sample();
    let mut live = full.stories[1].clone();
    live.cover = "LIVE.cover.jpg".to_string();
    let mut dead = full.stories[0].clone();
    dead.cover = "DEAD.cover.jpg".to_string();
    let mut shared = full.stories[0].clone();
    shared.key = "SHAR".to_string();
    shared.title = "A Shared Cover Copy".to_string();
    shared.cover = live.cover.clone();

    let mut library = Library::sample();
    library.stories = vec![live];
    let (_, mut store, _) = crate::model::Store::open(&dir);
    store.save(&library).expect("save the live book");
    let trash = vec![trashed_story(&dead, 1), trashed_story(&shared, 2)];
    super::stories::save_trash(&dir, &trash).expect("save the bin");

    let dead_cover = crate::model::cover_path(&dir, "DEAD.cover.jpg").expect("dead cover");
    let dead_thumb =
        crate::model::cover_thumb_path(&dir, "DEAD.cover.jpg").expect("dead thumb");
    let live_cover = crate::model::cover_path(&dir, "LIVE.cover.jpg").expect("live cover");
    let live_thumb =
        crate::model::cover_thumb_path(&dir, "LIVE.cover.jpg").expect("live thumb");
    for path in [&dead_cover, &dead_thumb, &live_cover, &live_thumb] {
        std::fs::write(path, b"cover bytes").expect("cover file");
    }

    let mut app = test_app(library);
    app.store = Some(store);
    app.cover_dir = Some(dir.clone());
    app.trash = trash;
    app.trash_next_id = 3;
    app.empty_trash_now();

    assert!(
        !app.dirty,
        "the bin save finished: {:?}",
        app.toast.as_ref().map(|toast| &toast.text)
    );
    assert!(app.trash.is_empty());
    assert!(
        !dead_cover.exists() && !dead_thumb.exists(),
        "an unused cover goes with the emptied bin"
    );
    assert!(
        live_cover.exists() && live_thumb.exists(),
        "a cover the live story still uses must survive the empty bin"
    );
    let loaded = super::stories::load_trash(&dir, &app.library);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert!(loaded.items.is_empty());
    assert!(app
        .toast
        .as_ref()
        .is_some_and(|toast| !toast.error && toast.text.contains("Bin emptied")));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn emptying_the_bin_keeps_bin_and_covers_when_the_save_fails() {
    let dir = bin_dir("empty-fails");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let full = Library::sample();
    let mut live = full.stories[1].clone();
    live.cover = "LIVE.cover.jpg".to_string();
    let mut dead = full.stories[0].clone();
    dead.cover = "DEAD.cover.jpg".to_string();
    let mut library = Library::sample();
    library.stories = vec![live];
    let (_, mut store, _) = crate::model::Store::open(&dir);
    store.save(&library).expect("save the live book");
    super::stories::save_trash(&dir, &[trashed_story(&dead, 1)]).expect("save the bin");

    let dead_cover = crate::model::cover_path(&dir, "DEAD.cover.jpg").expect("dead cover");
    let dead_thumb =
        crate::model::cover_thumb_path(&dir, "DEAD.cover.jpg").expect("dead thumb");
    for path in [&dead_cover, &dead_thumb] {
        std::fs::write(path, b"cover bytes").expect("cover file");
    }

    let mut app = test_app(library);
    app.store = Some(store);
    app.cover_dir = Some(dir.clone());
    app.trash = vec![trashed_story(&dead, 1)];
    app.trash_next_id = 2;
    // Make the save write config.json so the blocked path fails the save.
    app.library.writing_size = 21.0;
    std::fs::remove_file(dir.join("config.json")).expect("remove config");
    std::fs::create_dir(dir.join("config.json")).expect("block config");
    app.empty_trash_now();

    assert!(app.toast.as_ref().is_some_and(|toast| toast.error));
    assert!(app.dirty, "the empty bin is retried");
    assert_eq!(app.trash.len(), 1, "the bin must stay when it could not be saved");
    assert_eq!(app.trash[0].title(), dead.title);
    assert!(
        dead_cover.exists() && dead_thumb.exists(),
        "covers must stay when the empty bin is not durable"
    );
    let on_disk = super::stories::load_trash(&dir, &app.library);
    assert!(on_disk.warnings.is_empty(), "{:?}", on_disk.warnings);
    assert_eq!(on_disk.items.len(), 1);
    assert_eq!(on_disk.items[0].title(), dead.title);

    std::fs::remove_dir(dir.join("config.json")).expect("unblock config");
    app.empty_trash_now();
    assert!(
        !app.dirty,
        "the retry finished: {:?}",
        app.toast.as_ref().map(|toast| &toast.text)
    );
    assert!(app.trash.is_empty());
    assert!(!dead_cover.exists() && !dead_thumb.exists());
    let loaded = super::stories::load_trash(&dir, &app.library);
    assert!(loaded.items.is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn protect_keeps_the_newer_copy_when_two_items_share_an_id() {
    let dir = bin_dir("same-id-newer");
    let full = Library::sample();
    let mut older = full.stories[0].clone();
    older.chapters[0].body = "Older trashed copy.".to_string();
    let mut newer = older.clone();
    newer.chapters[0].body = "Newer trashed copy.".to_string();
    super::stories::save_trash(&dir, &[trashed_story(&older, 1)]).expect("old bin");

    super::stories::protect_trash_for_save(&dir, &[trashed_story(&newer, 1)])
        .expect("protect the newer item");
    let bin: Vec<TrashItem> =
        serde_json::from_str(&std::fs::read_to_string(dir.join("trash.json")).expect("bin"))
            .expect("bin JSON");
    assert_eq!(bin.len(), 1);
    match &bin[0] {
        TrashItem::Story { story, .. } => {
            assert_eq!(story.chapters[0].body, "Newer trashed copy.")
        }
        other => panic!("expected a story, got {}", other.title()),
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_stale_id_left_in_the_bin_is_not_reused_after_a_restart() {
    let dir = bin_dir("reused-id");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let full = Library::sample();
    let mut restored = full.clone();
    restored.stories[0].chapters[0]
        .body
        .push_str("\n\nRestored version.");
    let mut older = restored.stories[0].clone();
    older.chapters[0].body = "Old trashed version.".to_string();

    let (_, mut store, _) = crate::model::Store::open(&dir);
    store.save(&restored).expect("save the restored library");
    super::stories::save_trash(&dir, &[trashed_story(&older, 1)])
        .expect("stale old bin entry");

    // As on startup: the stale entry is filtered from the visible bin, but
    // its id is still on disk and must not be handed out again.
    let loaded = super::stories::load_trash(&dir, &restored);
    assert!(loaded.items.is_empty(), "the live restored book wins");
    assert_eq!(loaded.next_id, 2, "id 1 is still in trash.json");
    let (on_disk, store_after, _) = crate::model::Store::open(&dir);

    let mut app = test_app(on_disk);
    app.store = Some(store_after);
    app.cover_dir = Some(dir.clone());
    app.trash = loaded.items;
    app.trash_next_id = loaded.next_id.max(1);
    app.library.stories[0].chapters[0]
        .body
        .push_str("\n\nNewer after restart.");
    let victim_key = app.library.stories[0].key.clone();
    let victim_title = app.library.stories[0].title.clone();
    app.delete_story_now(victim_key.clone());
    assert_eq!(app.trash.len(), 1);
    assert_eq!(app.trash[0].id(), 2, "the new delete gets a fresh id");

    // Stop the save after the book file work, as a failed config write does.
    std::fs::remove_file(dir.join("config.json")).expect("remove config");
    std::fs::create_dir(dir.join("config.json")).expect("block config");
    app.save_now();
    assert!(app.toast.as_ref().is_some_and(|toast| toast.error));
    assert!(app.dirty);

    let bin: Vec<TrashItem> =
        serde_json::from_str(&std::fs::read_to_string(dir.join("trash.json")).expect("bin"))
            .expect("bin JSON");
    let newer = bin
        .iter()
        .find(|item| item.id() == 2 && item.title() == victim_title)
        .expect("the newer copy must be in the bin");
    match newer {
        TrashItem::Story { story, .. } => assert!(
            story.chapters[0].body.contains("Newer after restart."),
            "the newer edited copy must be kept, not the older one"
        ),
        _ => panic!("expected a story"),
    }
    assert!(
        !dir.join("stories").join(format!("{victim_key}.json")).exists(),
        "the book file was removed only after the newer copy was safe"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_damaged_bin_file_is_kept_reported_and_never_called_empty() {
    let dir = bin_dir("damaged");
    let library = Library::sample();
    std::fs::write(dir.join("trash.json"), "{not a bin").expect("broken bin");

    let loaded = super::stories::load_trash(&dir, &library);
    assert!(loaded.items.is_empty());
    assert!(
        loaded
            .warnings
            .iter()
            .any(|warning| warning.contains("trash.json")),
        "{:?}",
        loaded.warnings
    );
    let backups = std::fs::read_dir(&dir)
        .expect("data folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("trash.json.broken-"))
        .count();
    assert_eq!(backups, 1, "the damaged bin must be kept before it is replaced");

    // Saving a fresh bin does not touch the kept copy.
    super::stories::save_trash(&dir, &[]).expect("save an empty bin");
    assert!(dir.join("trash.json").is_file());
    let backups = std::fs::read_dir(&dir)
        .expect("data folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("trash.json.broken-"))
        .count();
    assert_eq!(backups, 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[test]
fn a_locked_bin_is_kept_and_stops_a_delete_before_the_book_file_goes() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = bin_dir("locked");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let library = Library::sample();
    let (_, store, _) = crate::model::Store::open(&dir);
    let mut store = store;
    store.save(&library).expect("save the books");

    super::stories::save_trash(&dir, &[]).expect("start with a valid empty bin");
    let locked_bytes = std::fs::read(dir.join("trash.json")).expect("empty bin");
    let victim_key = library.stories[0].key.clone();
    let victim_title = library.stories[0].title.clone();
    let victim_file = dir.join("stories").join(format!("{victim_key}.json"));
    assert!(victim_file.is_file());
    let holder = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(dir.join("trash.json"))
        .expect("lock trash.json");

    let mut app = test_app(library.clone());
    app.store = Some(store);
    app.cover_dir = Some(dir.clone());
    app.delete_story_now(victim_key.clone());
    app.save_now();

    assert!(
        app.toast.as_ref().is_some_and(|toast| toast.error),
        "the failed save must be visible"
    );
    assert!(app.dirty, "the save is retried once the bin is free");
    assert!(
        victim_file.is_file(),
        "the book file must not be removed before its bin copy is safe"
    );
    drop(holder);
    assert_eq!(
        std::fs::read(dir.join("trash.json")).expect("bin"),
        locked_bytes,
        "the locked bin must be kept untouched"
    );

    app.save_now();
    assert!(
        !app.dirty,
        "after unlocking, the delete is saved: {:?}",
        app.toast.as_ref().map(|t| &t.text)
    );
    assert!(!victim_file.exists(), "now the book file may go");
    let loaded = super::stories::load_trash(&dir, &app.library);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(loaded.items.len(), 1);
    assert_eq!(loaded.items[0].title(), victim_title);

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[test]
fn a_bin_that_could_not_be_kept_at_start_is_kept_before_a_later_save() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = bin_dir("locked-load");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let full = Library::sample();
    let victim = full.stories[0].clone();
    let mut live = full.clone();
    live.stories.remove(0);
    let (_, mut store, _) = crate::model::Store::open(&dir);
    store.save(&live).expect("save the live book");
    super::stories::save_trash(&dir, &[trashed_story(&victim, 1)]).expect("save the bin");

    let bin_before = std::fs::read(dir.join("trash.json")).expect("bin bytes");
    let holder = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(dir.join("trash.json"))
        .expect("lock trash.json");
    let loaded = super::stories::load_trash(&dir, &live);
    assert!(loaded.unbacked, "the locked bin could not be kept aside yet");
    assert!(loaded.items.is_empty());
    assert!(!loaded.warnings.is_empty());
    store.mark_trash_unbacked();

    let mut app = test_app(live);
    app.store = Some(store);
    app.cover_dir = Some(dir.clone());
    app.library.stories[0].chapters[0]
        .body
        .push_str("\n\nAn edit after the locked start.");
    app.mark_dirty();
    app.save_now();
    // Story edits still reach the book; only the bin waits for its unlock.
    assert!(
        std::fs::read_to_string(dir.join("stories").join(format!(
            "{}.json",
            app.library.stories[0].key
        )))
        .expect("book file")
        .contains("An edit after the locked start."),
        "the edited story was saved"
    );
    assert!(app.dirty, "the bin still waits for its retry");
    assert!(app.toast.as_ref().is_some_and(|toast| toast.error));
    drop(holder);
    assert_eq!(
        std::fs::read(dir.join("trash.json")).expect("bin bytes"),
        bin_before,
        "the locked bin must not be touched"
    );

    app.save_now();
    assert!(
        !app.dirty,
        "the save finished: {:?}",
        app.toast.as_ref().map(|toast| &toast.text)
    );
    let backups: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
        .expect("data folder")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().starts_with("trash.json.broken-"))
                .unwrap_or(false)
        })
        .collect();
    assert_eq!(backups.len(), 1, "the old bin must be kept before a fresh one is written");
    let kept: Vec<TrashItem> =
        serde_json::from_str(&std::fs::read_to_string(&backups[0]).expect("kept bin"))
            .expect("kept bin JSON");
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].title(), victim.title);

    let fresh = super::stories::load_trash(&dir, &app.library);
    assert!(fresh.warnings.is_empty(), "{:?}", fresh.warnings);
    assert!(fresh.items.is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[test]
fn a_failed_bin_write_keeps_the_restored_copy_until_the_retry() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = bin_dir("locked-restore");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let full = Library::sample();
    let restored = full.stories[0].clone();
    let mut live = full.clone();
    live.stories.remove(0);
    let (_, mut store, _) = crate::model::Store::open(&dir);
    store.save(&live).expect("save the live book");
    let original = [trashed_story(&restored, 1)];
    super::stories::save_trash(&dir, &original).expect("save the bin");
    let bin_before = std::fs::read(dir.join("trash.json")).expect("bin bytes");

    let holder = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(dir.join("trash.json"))
        .expect("lock trash.json");
    let mut app = test_app(live);
    app.store = Some(store);
    app.cover_dir = Some(dir.clone());
    app.trash = vec![trashed_story(&restored, 1)];
    app.trash_next_id = 2;
    app.restore_trash(1);
    app.save_now();

    assert!(
        app.toast.as_ref().is_some_and(|toast| toast.error),
        "the failed bin write must be visible"
    );
    assert!(app.dirty, "the final bin write is retried");
    assert!(
        dir.join("stories").join(format!("{}.json", restored.key)).is_file(),
        "the restored book is safe before the bin lets go of its copy"
    );
    drop(holder);
    assert_eq!(
        std::fs::read(dir.join("trash.json")).expect("bin bytes"),
        bin_before,
        "the locked bin was left untouched"
    );

    app.save_now();
    assert!(
        !app.dirty,
        "after unlocking the bin is updated: {:?}",
        app.toast.as_ref().map(|toast| &toast.text)
    );
    let loaded = super::stories::load_trash(&dir, &app.library);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert!(loaded.items.is_empty());
    assert!(dir.join("stories").join(format!("{}.json", restored.key)).is_file());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_deleted_story_is_in_the_bin_before_its_file_can_go() {
    let dir = bin_dir("delete-first");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let library = Library::sample();
    let (_, mut store, _) = crate::model::Store::open(&dir);
    store.save(&library).expect("save the books");
    let victim = &library.stories[0];
    let victim_file = dir.join("stories").join(format!("{}.json", victim.key));

    let mut app = test_app(library.clone());
    app.store = Some(store);
    app.cover_dir = Some(dir.clone());
    app.delete_story_now(victim.key.clone());
    assert!(victim_file.is_file(), "deleting only touches memory so far");

    // Make the config write fail after the store has already removed the book
    // file, like a config.json held open by another program.
    std::fs::remove_file(dir.join("config.json")).expect("remove config");
    std::fs::create_dir(dir.join("config.json")).expect("block config");
    app.save_now();

    assert!(app.toast.as_ref().is_some_and(|toast| toast.error));
    assert!(app.dirty);
    assert!(!victim_file.exists(), "the delete reached the book file");
    let loaded = super::stories::load_trash(&dir, &app.library);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert!(
        loaded.items.iter().any(|item| item.title() == victim.title),
        "the deleted story must already be safe in the bin"
    );

    // Once the blocker is gone the retry finishes cleanly.
    std::fs::remove_dir(dir.join("config.json")).expect("unblock config");
    app.save_now();
    assert!(!app.dirty, "{:?}", app.toast.as_ref().map(|t| &t.text));
    assert!(dir.join("config.json").is_file());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn restoring_and_deleting_in_one_save_keeps_both_copies_until_committed() {
    let dir = bin_dir("mixed");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let full = Library::sample();
    let restored = full.stories[0].clone();
    let victim = full.stories[1].clone();
    let mut live = full.clone();
    live.stories.remove(0); // `restored` is only in the bin at first.
    let (_, mut store, _) = crate::model::Store::open(&dir);
    store.save(&live).expect("save the live book");
    super::stories::save_trash(&dir, &[trashed_story(&restored, 1)]).expect("save the bin");
    assert!(!dir.join("stories").join(format!("{}.json", restored.key)).exists());

    let mut app = test_app(live);
    app.store = Some(store);
    app.cover_dir = Some(dir.clone());
    app.trash = vec![trashed_story(&restored, 1)];
    app.trash_next_id = 2;

    // Mixed change in one save: put the story back and delete the other one.
    app.restore_trash(1);
    app.delete_story_now(victim.key.clone());
    assert!(app.library.story(&restored.key).is_some());
    assert!(app.library.story(&victim.key).is_none());

    // The config write fails after the store did its file work.
    std::fs::remove_file(dir.join("config.json")).expect("remove config");
    std::fs::create_dir(dir.join("config.json")).expect("block config");
    app.save_now();
    assert!(app.toast.as_ref().is_some_and(|toast| toast.error));
    assert!(app.dirty);

    // The restored book is on disk, the deleted one is safe in the bin, and the
    // bin still holds the restored copy because the save did not finish.
    assert!(dir.join("stories").join(format!("{}.json", restored.key)).is_file());
    let text = std::fs::read_to_string(dir.join("trash.json")).expect("bin");
    let bin: Vec<TrashItem> = serde_json::from_str(&text).expect("valid bin");
    assert!(bin.iter().any(|item| item.title() == restored.title));
    assert!(bin.iter().any(|item| item.title() == victim.title));

    // A restart after that uncommitted save resolves the overlapping copies:
    // the live restored book wins, the deleted one stays in the bin.
    std::fs::remove_dir(dir.join("config.json")).expect("unblock config");
    let (on_disk, _, _) = crate::model::Store::open(&dir);
    assert!(on_disk.story(&restored.key).is_some());
    let loaded = super::stories::load_trash(&dir, &on_disk);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(
        loaded.items.len(),
        1,
        "{:?}",
        loaded.items.iter().map(TrashItem::title).collect::<Vec<_>>()
    );
    assert_eq!(loaded.items[0].title(), victim.title);

    // The retry writes the final bin and empties the old overlapping entry.
    app.save_now();
    assert!(!app.dirty, "{:?}", app.toast.as_ref().map(|t| &t.text));
    let loaded = super::stories::load_trash(&dir, &app.library);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(loaded.items.len(), 1);
    assert_eq!(loaded.items[0].title(), victim.title);
    assert!(dir.join("stories").join(format!("{}.json", restored.key)).is_file());
    assert!(!dir.join("stories").join(format!("{}.json", victim.key)).exists());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_cached_find_matches_a_fresh_one_and_notices_edits() {
    let text = "Mira MIRA Mira";
    let mut cache = None;
    let first = find_ranges_cached(&mut cache, text, "mira", false, false);
    let second = find_ranges_cached(&mut cache, text, "mira", false, false);
    assert_eq!(first, second);
    assert_eq!(first, find_char_ranges(text, "mira", false));

    let edited = find_ranges_cached(&mut cache, "Mira", "mira", false, false);
    assert_eq!(edited.len(), 1);
    let exact = find_ranges_cached(&mut cache, text, "Mira", true, false);
    assert_eq!(exact, find_char_ranges(text, "Mira", true));
}

#[test]
fn export_targets_for_docx_end_with_docx() {
    let story = Library::sample().stories[0].clone();
    let dir = std::env::temp_dir().join(format!("folio-docx-targets-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("folder");

    let targets = export_targets(&story, "Draft", &dir, ExportKind::Docx);
    assert_eq!(targets.len(), 1);
    assert!(targets[0].to_string_lossy().ends_with(".docx"));
    assert_eq!(targets[0].file_name().unwrap(), "Draft.docx");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn export_targets_for_epub_end_with_epub() {
    let story = Library::sample().stories[0].clone();
    let dir = std::env::temp_dir().join(format!("folio-epub-targets-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("folder");

    let targets = export_targets(&story, "Draft", &dir, ExportKind::Epub);
    assert_eq!(targets.len(), 1);
    assert!(targets[0].to_string_lossy().ends_with(".epub"));
    assert_eq!(targets[0].file_name().unwrap(), "Draft.epub");

    let _ = std::fs::remove_dir_all(&dir);
}

fn generated_run() -> GenChapterRun {
    GenChapterRun {
        story_id: "S1".to_string(),
        chapter_id: "S1-004".to_string(),
        title: "Chapter 4".to_string(),
        title_given: false,
        ending: "The decision lands and the scene settles.".to_string(),
        words: 2000,
        steering: String::new(),
        blocks: vec!["1. One.".to_string(), "2. Two.".to_string()],
        next: 0,
        text: String::new(),
        planned_blocks: 2,
        closed: false,
    }
}

/// A job without a worker: enough to decide whether a new run may start.
fn running_job() -> Job {
    let (_tx, rx) = mpsc::channel();
    Job {
        kind: JobKind::Action(Action::Continue),
        story_id: String::new(),
        chapter_id: String::new(),
        stream: StreamFold::default(),
        rx,
        cancel: Arc::new(AtomicBool::new(false)),
        _started: Instant::now(),
    }
}

#[test]
fn starting_a_generation_creates_an_empty_chapter_and_a_draft() {
    let mut story = Library::sample().stories[0].clone();
    story.next_chapter = 4;
    let chapter = new_generated_chapter(&story, "Chapter 4");
    assert_eq!(chapter.key, crate::model::chapter_key(&story.key, 4));
    assert_eq!(chapter.title, "Chapter 4");
    assert!(chapter.body.is_empty());
    assert!(chapter.summary.is_empty());
    assert!(chapter.chat.is_empty());
    assert!(chapter.formats.is_empty());

    let draft = generated_draft("", false);
    assert_eq!(draft.action, "generate");
    assert!(draft.text.is_empty());
    assert_eq!(draft.base_hash, crate::model::content_hash(""));
    assert!(!draft.stopped);
}

#[test]
fn a_given_title_survives_the_plan() {
    assert_eq!(
        resolve_generated_title("The Salt Road", Some("A Turning Point"), "Chapter 4"),
        "The Salt Road"
    );
    // Whitespace around the typed title is trimmed, not treated as empty.
    assert_eq!(
        resolve_generated_title("  The Salt Road  ", None, "Chapter 4"),
        "The Salt Road"
    );
}

#[test]
fn an_empty_title_is_taken_from_the_plan() {
    assert_eq!(
        resolve_generated_title("   ", Some("  A Turning Point "), "Chapter 4"),
        "A Turning Point"
    );
}

#[test]
fn an_empty_title_without_a_plan_title_stays_chapter_n() {
    assert_eq!(resolve_generated_title("", None, "Chapter 4"), "Chapter 4");
    assert_eq!(
        resolve_generated_title(" \n ", Some("   "), "Chapter 4"),
        "Chapter 4"
    );
}

#[test]
fn accepting_a_generated_chapter_fills_its_body() {
    let story = Library::sample().stories[0].clone();
    let mut chapter = new_generated_chapter(&story, "Chapter 4");
    chapter.draft = Some(generated_draft("First block.\n\nSecond block.", true));
    let draft = chapter.draft.take().expect("the generated draft");
    assert_eq!(
        apply_draft(&draft, &chapter.body).expect("a draft against the empty body"),
        "First block.\n\nSecond block."
    );
    accept_into(&mut chapter, &draft).expect("accept the generated chapter");
    assert_eq!(chapter.body, "First block.\n\nSecond block.");
    assert!(chapter.draft.is_none(), "a second click finds nothing");
}

#[test]
fn stopping_a_generation_keeps_the_finished_blocks() {
    let first = append_generated_block("", "First block.");
    let finished = append_generated_block(&first, "Second block.");
    let draft = generated_draft(&finished, true);
    assert!(draft.text.contains("First block."));
    assert!(draft.text.contains("Second block."));
    assert!(draft.text.contains("\n\n"));
    assert!(draft.stopped);
    // A stopped draft is still against the empty body, so Accept can use it.
    assert!(apply_draft(&draft, "").is_ok());
}

#[test]
fn deleting_the_chapter_cancels_the_generation() {
    let mut run = Some(generated_run());
    assert!(!clear_generation_for(&mut run, "other", "S1-004"));
    assert!(run.is_some(), "another chapter's run stays");
    assert!(!clear_generation_for(&mut run, "S1", "other"));
    assert!(run.is_some());
    assert!(clear_generation_for(&mut run, "S1", "S1-004"));
    assert!(run.is_none(), "the deleted chapter's run is gone");

    let mut run = Some(generated_run());
    assert!(clear_generation_for(&mut run, "S1", ""));
    assert!(run.is_none(), "story deletion clears every one of its runs");
}

#[test]
fn deleting_a_generated_draft_removes_only_an_empty_chapter() {
    let mut story = Library::sample().stories[0].clone();
    let mut chapter = story.chapters[0].clone();
    chapter.key = "SAMPLE-099".to_string();
    chapter.body.clear();
    chapter.summary.clear();
    story.chapters.push(chapter);
    let len = story.chapters.len();
    assert!(remove_empty_generated_chapter(&mut story, "SAMPLE-099"));
    assert_eq!(story.chapters.len(), len - 1);
    assert!(story.open_chapter < story.chapters.len());

    // A chapter with text is kept: never destroy typed prose.
    let mut chapter = story.chapters[0].clone();
    chapter.key = "SAMPLE-100".to_string();
    story.chapters.push(chapter);
    assert!(!remove_empty_generated_chapter(&mut story, "SAMPLE-100"));
    assert_eq!(story.chapters.len(), len);
    assert!(!remove_empty_generated_chapter(&mut story, "missing"));
}

#[test]
fn generation_is_blocked_while_another_job_runs() {
    let job = running_job();
    assert!(generation_is_blocked(Some(&job)));
    assert!(!generation_is_blocked(None));
}

#[test]
fn the_generation_writes_content_then_one_closing_block() {
    // Planned content done, still short: another content block.
    assert_eq!(
        next_generation_step(false, 2, 2, 2000, 1100, 2),
        NextBlock::Content(2)
    );
    // Content done and close to the target: the closing block comes next.
    assert_eq!(
        next_generation_step(false, 2, 2, 2000, 1800, 2),
        NextBlock::Closing
    );
    // Once the closing block is written, the chapter is done.
    assert_eq!(
        next_generation_step(true, 3, 3, 2000, 1900, 2),
        NextBlock::Done
    );
}

#[test]
fn missing_summaries_lists_only_chapters_in_the_recent_window() {
    let library = Library::sample();
    let story = &library.stories[0];
    // The sample's last chapter has no summary yet.
    let missing = missing_recent_summaries(story, 3);
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0], story.chapters[2].key);

    let mut filled = story.clone();
    filled.chapters[2].summary = "Filled in.".to_string();
    assert!(missing_recent_summaries(&filled, 3).is_empty());
}

#[test]
fn every_plan_gets_a_closing_beat() {
    let mut beats = vec!["1. One.".to_string(), "2. Two.".to_string()];
    add_closing_beat(&mut beats);
    assert_eq!(beats.len(), 3);
    assert_eq!(
        beats[2],
        "3. Aftermath: the consequence lands; nothing new begins."
    );
}

#[test]
fn a_short_block_continues_instead_of_ending_the_chapter() {
    // 1100 of 2000 words after the planned blocks: keep writing.
    assert!(needs_another_block(2000, 1100, 2, 2));
    assert!(needs_another_block(2000, 900, 1, 2));
    // Within 15% of the target is close enough.
    assert!(!needs_another_block(2000, 1750, 2, 2));
    // The extra blocks are capped.
    assert!(!needs_another_block(2000, 1000, 8, 2));
}

#[test]
fn draft_text_while_writing_keeps_finished_blocks() {
    assert_eq!(
        draft_text_while_writing("", "Second block."),
        "Second block."
    );
    assert_eq!(
        draft_text_while_writing(" \n ", "Second block."),
        "Second block."
    );
    let growing = draft_text_while_writing("First block.\n", "Se");
    assert_eq!(growing, "First block.\n\nSe");
    assert!(growing.contains("First block."));
    let growing = draft_text_while_writing("First block.\n\n", "Second block.  ");
    assert_eq!(
        growing, "First block.\n\nSecond block.  ",
        "the streaming text must not be trimmed while it grows"
    );
}

fn test_app(library: Library) -> FolioApp {
    let active_story = library
        .active_story
        .min(library.stories.len().saturating_sub(1));
    let active_chapter = library
        .stories
        .get(active_story)
        .map(|story| story.open_chapter.min(story.chapters.len().saturating_sub(1)))
        .unwrap_or(0);
    FolioApp {
        library,
        store: None,
        cover_dir: None,
        shot: None,
        activated: None,
        active_story,
        active_chapter,
        page: Page::Write,
        settings_section: SettingsSection::General,
        trash_open: false,
        right_open: false,
        right_tab: Tab::Ai,
        desk_width: 378.0,
        show_key: false,
        banned_draft: String::new(),
        new_story_title: String::new(),
        new_story_premise: String::new(),
        new_story_setup: StorySetup::default(),
        new_chapter_open: false,
        new_chapter_title: String::new(),
        story_editor_story_id: None,
        story_title_draft: String::new(),
        story_premise_draft: String::new(),
        story_setup_draft: StorySetup::default(),
        chapter_editor: None,
        confirm: None,
        trash: Vec::new(),
        trash_next_id: 1,
        lore_editor: None,
        lore_proposal: None,
        assistant_proposal: None,
        assistant_ask: String::new(),
        lore_search: String::new(),
        system_fonts: Vec::new(),
        cover_textures: HashMap::new(),
        lore_filter: String::new(),
        ai_input: String::new(),
        job: None,
        summary_queue: VecDeque::new(),
        summary_run: None,
        summary_batch: None,
        models: Vec::new(),
        models_from: String::new(),
        models_rx: None,
        models_error: None,
        test_rx: None,
        test_status: None,
        probe: Probe::Idle,
        probe_from: String::new(),
        toast: None,
        dirty: false,
        last_edit: Instant::now(),
        save_retry_at: None,
        find_query: String::new(),
        find_replacement: String::new(),
        find_match_case: false,
        find_whole_word: false,
        find_replace: false,
        find_index: None,
        find_focus: false,
        find_cache: None,
        pending_selection: None,
        editor_selection: None,
        editor_pending_format: None,
        show_lore_triggers: false,
        lore_menu_hit: None,
        lore_focus: None,
        lore_scroll: false,
        gen_run: None,
        generate_open: false,
        generate_title: String::new(),
        generate_words: 2000,
        generate_steering: String::new(),
        generate_missing: Vec::new(),
        generate_after_summaries: false,
        draft_live: None,
        draft_error: None,
        draft_follow: false,
        draft_reveal: false,
        rewrite_nudge: false,
        scroll_chat: false,
        chat_follow: false,
        export_kind: ExportKind::Pdf,
        export_dir: String::new(),
        export_name: String::new(),
        export_names: HashMap::new(),
        export_existing: None,
        export_existing_stamps: None,
        export_status: None,
        export_written: None,
    }
}

fn fake_job(
    kind: JobKind,
    story_id: &str,
    chapter_id: &str,
) -> (Job, Arc<AtomicBool>, mpsc::Sender<StreamEvent>) {
    let (tx, rx) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    (
        Job {
            kind,
            story_id: story_id.to_string(),
            chapter_id: chapter_id.to_string(),
            stream: StreamFold::default(),
            rx,
            cancel: Arc::clone(&cancel),
            _started: Instant::now(),
        },
        cancel,
        tx,
    )
}

fn summary_run_for(story_id: &str, chapter_id: &str, body: &str) -> SummaryRun {
    SummaryRun {
        story_id: story_id.to_string(),
        chapter_id: chapter_id.to_string(),
        source: body.to_string(),
        blocks: vec![0..body.len()],
        next: 0,
        parts: Vec::new(),
        base_len: body.chars().count(),
        base_hash: crate::model::content_hash(body),
        attempts: 0,
    }
}

fn generated_app() -> (FolioApp, String, String) {
    let mut library = Library::sample();
    let story_id = library.stories[0].key.clone();
    let title = "Chapter 99";
    let chapter_id;
    {
        let story = &mut library.stories[0];
        let mut chapter = new_generated_chapter(story, title);
        chapter_id = chapter.key.clone();
        chapter.draft = Some(generated_draft("", false));
        story.chapters.push(chapter);
        story.next_chapter = story.next_chapter.max(1).saturating_add(1);
        story.open_chapter = story.chapters.len() - 1;
    }
    let active_chapter = library.stories[0].open_chapter;
    let mut app = test_app(library);
    app.active_story = 0;
    app.active_chapter = active_chapter;
    app.library.active_story = 0;
    app.gen_run = Some(GenChapterRun {
        story_id: story_id.clone(),
        chapter_id: chapter_id.clone(),
        title: title.to_string(),
        title_given: false,
        ending: String::new(),
        words: 2000,
        steering: String::new(),
        blocks: Vec::new(),
        next: 0,
        text: String::new(),
        planned_blocks: 2,
        closed: false,
    });
    (app, story_id, chapter_id)
}

#[test]
fn undo_replacement_never_overwrites_a_chapter_that_changed_afterwards() {
    let mut story = Library::sample().stories[0].clone();
    let chapter_id = story.chapters[0].key.clone();
    let before = "The door was red.".to_string();
    let after = "The gate was red.".to_string();
    story
        .chapter_mut(&chapter_id)
        .expect("chapter")
        .set_body(after.clone());
    let undo = ReplaceUndo {
        story_id: story.key.clone(),
        chapters: vec![ReplaceChange {
            chapter_id: chapter_id.clone(),
            before: before.clone(),
            after: after.clone(),
        }],
    };
    let (restored, skipped) = restore_replace_undo(&mut story, &undo);
    assert_eq!((restored, skipped), (1, 0));
    assert_eq!(story.chapter(&chapter_id).expect("chapter").body, before);

    // The author kept typing after the replacement: undo must leave it alone.
    let typed = "The gate was red. Then the bell rang.".to_string();
    story
        .chapter_mut(&chapter_id)
        .expect("chapter")
        .set_body(typed.clone());
    let (restored, skipped) = restore_replace_undo(&mut story, &undo);
    assert_eq!((restored, skipped), (0, 1));
    assert_eq!(story.chapter(&chapter_id).expect("chapter").body, typed);
}

#[test]
fn replace_in_book_undo_puts_back_only_untouched_chapters() {
    let mut library = Library::sample();
    {
        let story = &mut library.stories[0];
        story.chapters[0].set_body("The door was red.".to_string());
        story.chapters[1].set_body("Another door.".to_string());
        for chapter in story.chapters.iter_mut().skip(2) {
            chapter.set_body("Nothing to change.".to_string());
        }
    }
    let mut app = test_app(library);
    let story_id = app.story_id();
    let first = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    let second = app.library.story(&story_id).unwrap().chapters[1].key.clone();
    app.replace_in_book("door", "gate", false, false, None);
    assert_eq!(
        app.library
            .story(&story_id)
            .unwrap()
            .chapter(&first)
            .unwrap()
            .body,
        "The gate was red."
    );
    assert_eq!(
        app.library
            .story(&story_id)
            .unwrap()
            .chapter(&second)
            .unwrap()
            .body,
        "Another gate."
    );
    app.library
        .story_mut(&story_id)
        .unwrap()
        .chapter_mut(&first)
        .unwrap()
        .set_body("The gate was red. More typing.".to_string());
    let snapshot = match app.toast.as_ref().and_then(|toast| toast.undo.clone()) {
        Some(UndoAction::Replace(snapshot)) => snapshot,
        _ => panic!("the replace notice must carry an undo"),
    };
    app.restore_replacement(snapshot);
    assert_eq!(
        app.library
            .story(&story_id)
            .unwrap()
            .chapter(&first)
            .unwrap()
            .body,
        "The gate was red. More typing.",
        "the edited chapter is left alone"
    );
    assert_eq!(
        app.library
            .story(&story_id)
            .unwrap()
            .chapter(&second)
            .unwrap()
            .body,
        "Another door.",
        "the untouched chapter is put back"
    );
}

#[test]
fn last_paragraph_range_handles_crlf_and_spaced_blank_lines() {
    let crlf = "First.\r\n\r\nSecond paragraph.";
    let range = last_paragraph_range(crlf).expect("last paragraph");
    assert_eq!(slice_chars(crlf, &range), "Second paragraph.");

    let spaced = "First.\n \t \nSecond paragraph.";
    let range = last_paragraph_range(spaced).expect("last paragraph");
    assert_eq!(slice_chars(spaced, &range), "Second paragraph.");
}

#[test]
fn retry_keeps_a_waiting_draft_while_another_job_runs() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let chapter_id = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    let body = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap()
        .body
        .clone();
    let draft = prose_draft("continue", "A new line.", &body, None, None);
    app.library
        .story_mut(&story_id)
        .unwrap()
        .chapter_mut(&chapter_id)
        .unwrap()
        .draft = Some(draft);
    let (job, _cancel, _tx) = fake_job(JobKind::Action(Action::Continue), &story_id, &chapter_id);
    app.job = Some(job);
    app.retry_draft(story_id.clone(), chapter_id.clone());
    assert!(
        app.library
            .story(&story_id)
            .unwrap()
            .chapter(&chapter_id)
            .unwrap()
            .draft
            .is_some(),
        "Retry must keep the waiting draft while a job runs"
    );
    assert!(app.job.is_some());
}

#[test]
fn deleting_a_generated_draft_cancels_a_running_plan_and_removes_the_chapter() {
    let (mut app, story_id, chapter_id) = generated_app();
    let (job, cancel, _tx) = fake_job(
        JobKind::GenerateChapter {
            step: GenerateStep::Plan,
        },
        &story_id,
        &chapter_id,
    );
    app.job = Some(job);
    app.discard_draft(story_id.clone(), chapter_id.clone());
    assert!(
        cancel.load(Ordering::Relaxed),
        "the plan request must be cancelled"
    );
    assert!(app.job.is_none(), "the job is released at once");
    assert!(
        app.library
            .story(&story_id)
            .unwrap()
            .chapter(&chapter_id)
            .is_none(),
        "the empty generated chapter is removed"
    );
    assert!(app.gen_run.is_none());
    assert!(app.generate_open, "the generation window comes back");
}

#[test]
fn stopping_a_plan_keeps_a_stopped_draft_and_frees_the_job() {
    let (mut app, story_id, chapter_id) = generated_app();
    let (job, cancel, _tx) = fake_job(
        JobKind::GenerateChapter {
            step: GenerateStep::Plan,
        },
        &story_id,
        &chapter_id,
    );
    app.job = Some(job);
    app.cancel_generation();
    assert!(cancel.load(Ordering::Relaxed));
    assert!(app.job.is_none(), "Stop frees the job slot at once");
    let draft = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap()
        .draft
        .clone()
        .expect("draft kept");
    assert!(draft.stopped);
    assert!(draft.text.is_empty());
    assert!(app
        .gen_run
        .as_ref()
        .is_some_and(|run| run.blocks.is_empty()));
}

#[test]
fn a_cancelled_plan_reply_does_not_start_the_first_block() {
    let (mut app, story_id, chapter_id) = generated_app();
    app.library.settings.base_url = "http://127.0.0.1:9/v1".to_string();
    app.library.settings.api_key = "test".to_string();
    app.library.settings.model = "test-model".to_string();
    let (job, cancel, tx) = fake_job(
        JobKind::GenerateChapter {
            step: GenerateStep::Plan,
        },
        &story_id,
        &chapter_id,
    );
    cancel.store(true, Ordering::Relaxed);
    tx.send(StreamEvent::Done { truncated: false }).unwrap();
    drop(tx);
    app.job = Some(job);
    let ctx = eframe::egui::Context::default();
    app.poll_job(&ctx);
    assert!(
        app.job.is_none(),
        "the cancelled plan must not start a block job"
    );
    assert!(
        app.gen_run.as_ref().is_some_and(|run| run.blocks.is_empty()),
        "no plan beats were applied"
    );
    let draft = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap()
        .draft
        .clone()
        .expect("draft");
    assert!(draft.stopped);
    assert!(draft.text.is_empty());
}

#[test]
fn stopping_a_finished_proofread_leaves_the_chapter_unchanged() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let chapter_id = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    let body = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap()
        .body
        .clone();
    let base_hash = crate::model::content_hash(&body);
    let (job, cancel, tx) = fake_job(JobKind::Proofread { base_hash }, &story_id, &chapter_id);
    tx.send(StreamEvent::Progress { done: 1, total: 1 })
        .unwrap();
    tx.send(StreamEvent::Delta(
        "A completely rewritten chapter.".to_string(),
    ))
    .unwrap();
    tx.send(StreamEvent::Done { truncated: false }).unwrap();
    drop(tx);
    app.job = Some(job);
    app.stop_proofread(story_id.clone(), chapter_id.clone());
    assert!(cancel.load(Ordering::Relaxed));
    assert!(app.job.is_none());
    let ctx = eframe::egui::Context::default();
    app.poll_job(&ctx);
    let after = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap()
        .body
        .clone();
    assert_eq!(after, body, "no correction may be applied after Stop");
}

#[test]
fn stopping_a_prose_draft_keeps_the_partial_text_as_a_waiting_draft() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let chapter_id = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    let body = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap()
        .body
        .clone();
    let draft = prose_draft("continue", "The wind changed before", &body, None, None);
    app.draft_live = Some(LiveDraft {
        story_id: story_id.clone(),
        chapter_id: chapter_id.clone(),
        draft,
        guard_attempt: 0,
    });
    let (job, cancel, _tx) = fake_job(JobKind::Action(Action::Continue), &story_id, &chapter_id);
    app.job = Some(job);
    app.stop_draft(story_id.clone(), chapter_id.clone());
    assert!(cancel.load(Ordering::Relaxed));
    assert!(app.job.is_none(), "Stop frees the job slot at once");
    assert!(app.draft_live.is_none());
    let waiting = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap()
        .draft
        .clone()
        .expect("waiting draft");
    assert!(waiting.stopped);
    assert_eq!(waiting.text, "The wind changed before");
    assert!(
        apply_draft(&waiting, &body).is_ok(),
        "the stopped draft can still be accepted or deleted"
    );
}

#[test]
fn stopping_a_brainstorm_keeps_the_answer_that_arrived() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let chapter_id = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    app.assistant_ask = "What should Mira do?".to_string();
    let (mut job, cancel, _tx) =
        fake_job(JobKind::Action(Action::Brainstorm), &story_id, &chapter_id);
    job.stream.text = "She should follow the saltglass.".to_string();
    app.job = Some(job);
    app.stop_chat(story_id.clone(), chapter_id.clone());
    assert!(cancel.load(Ordering::Relaxed));
    assert!(app.job.is_none());
    let chapter = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap();
    assert_eq!(
        chapter.chat.last().map(|message| message.text.as_str()),
        Some("She should follow the saltglass.")
    );
    assert!(app.assistant_ask.is_empty());
}

#[test]
fn a_summary_proposal_survives_accept_or_retry_while_a_job_runs() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let chapter_id = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    app.assistant_proposal = Some(AssistantProposal {
        story_id: story_id.clone(),
        chapter_id: chapter_id.clone(),
        ask: "Summarize this chapter.".to_string(),
        action: ai::AssistantAction::Summary,
    });
    let (job, _cancel, _tx) = fake_job(JobKind::Action(Action::Continue), &story_id, &chapter_id);
    app.job = Some(job);
    app.accept_assistant_proposal();
    assert!(
        app.assistant_proposal.is_some(),
        "Accept keeps the proposal while a job runs"
    );
    app.retry_assistant_proposal();
    assert!(
        app.assistant_proposal.is_some(),
        "Retry keeps the proposal while a job runs"
    );
    assert!(app.job.is_some());
}

#[test]
fn summarize_before_generation_waits_for_a_running_job() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let missing_id = app.library.story(&story_id).unwrap().chapters[2].key.clone();
    let other_id = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    app.generate_missing = vec![missing_id];
    let (job, _cancel, _tx) = fake_job(JobKind::Action(Action::Continue), &story_id, &other_id);
    app.job = Some(job);
    app.summarize_before_generation();
    assert!(!app.generate_after_summaries);
    assert!(app.summary_queue.is_empty());
    assert_eq!(app.generate_missing.len(), 1, "the missing list stays");
    assert!(app.summary_batch.is_none());
}

#[test]
fn deleting_the_summarized_chapter_clears_the_generate_wait_flag() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let chapter_id = app.library.story(&story_id).unwrap().chapters[1].key.clone();
    let queued_id = app.library.story(&story_id).unwrap().chapters[2].key.clone();
    let body = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap()
        .body
        .clone();
    app.generate_after_summaries = true;
    app.summary_batch = Some(SummaryBatch {
        total: 2,
        asked_title: String::new(),
    });
    app.summary_queue.push_back((story_id.clone(), queued_id));
    app.summary_run = Some(summary_run_for(&story_id, &chapter_id, &body));
    let (job, cancel, _tx) = fake_job(
        JobKind::Summary {
            step: SummaryStep::Block(0),
        },
        &story_id,
        &chapter_id,
    );
    app.job = Some(job);
    app.delete_chapter_now(story_id.clone(), chapter_id.clone());
    assert!(!app.generate_after_summaries);
    assert!(app.job.is_none());
    assert!(cancel.load(Ordering::Relaxed));
    assert!(app.summary_run.is_none());
    assert!(app.summary_batch.is_none());
    assert!(app.summary_queue.is_empty());
}

#[test]
fn deleting_the_story_clears_the_generate_wait_flag() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let chapter_id = app.library.story(&story_id).unwrap().chapters[1].key.clone();
    let body = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&chapter_id)
        .unwrap()
        .body
        .clone();
    app.generate_after_summaries = true;
    app.summary_batch = Some(SummaryBatch {
        total: 1,
        asked_title: String::new(),
    });
    app.summary_queue.push_back((story_id.clone(), chapter_id.clone()));
    app.summary_run = Some(summary_run_for(&story_id, &chapter_id, &body));
    let (job, cancel, _tx) = fake_job(
        JobKind::Summary {
            step: SummaryStep::Block(0),
        },
        &story_id,
        &chapter_id,
    );
    app.job = Some(job);
    app.delete_story_now(story_id.clone());
    assert!(!app.generate_after_summaries);
    assert!(app.job.is_none());
    assert!(cancel.load(Ordering::Relaxed));
    assert!(app.library.story(&story_id).is_none());
}

#[test]
fn a_manual_summary_never_starts_a_later_chapter_generation() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    app.library.stories[0].chapters[2].body = "Mira walked home through the salt.".to_string();
    app.library.stories[0].chapters[2].summary.clear();
    let before = app.library.story(&story_id).unwrap().chapters.len();
    // A stale wait flag from an earlier flow must not survive a manual Summarize.
    app.generate_after_summaries = true;
    app.summarize_chapter(0, 2);
    assert!(!app.generate_after_summaries);
    assert_eq!(
        app.library.story(&story_id).unwrap().chapters.len(),
        before,
        "no chapter may be generated without a Generate press"
    );
}

#[test]
fn draft_view_shows_a_failed_live_draft_only_on_its_own_chapter() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let first = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    let second = app.library.story(&story_id).unwrap().chapters[1].key.clone();
    let body_first = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&first)
        .unwrap()
        .body
        .clone();
    let body_second = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&second)
        .unwrap()
        .body
        .clone();
    let live = prose_draft("continue", "The wind changed", &body_first, None, None);
    app.draft_live = Some(LiveDraft {
        story_id: story_id.clone(),
        chapter_id: first.clone(),
        draft: live,
        guard_attempt: 0,
    });
    let stored_second = prose_draft("continue", "Another line.", &body_second, None, None);
    app.library
        .story_mut(&story_id)
        .unwrap()
        .chapter_mut(&second)
        .unwrap()
        .draft = Some(stored_second);
    app.draft_error = Some("The AI repeated the passage word for word.".to_string());

    let first_chapter = app.library.story(&story_id).unwrap().chapter(&first).unwrap();
    let view_first = draft_view(
        app.job.as_ref(),
        app.draft_live.as_ref(),
        app.gen_run.as_ref(),
        first_chapter.draft.as_ref(),
        app.draft_error.as_deref(),
        &story_id,
        &first,
    );
    assert_eq!(
        view_first,
        DraftView {
            live: true,
            streaming: false,
            error: true
        }
    );

    let second_chapter = app.library.story(&story_id).unwrap().chapter(&second).unwrap();
    let view_second = draft_view(
        app.job.as_ref(),
        app.draft_live.as_ref(),
        app.gen_run.as_ref(),
        second_chapter.draft.as_ref(),
        app.draft_error.as_deref(),
        &story_id,
        &second,
    );
    assert_eq!(
        view_second,
        DraftView {
            live: false,
            streaming: false,
            error: false
        },
        "a stored draft on another chapter must not inherit the error"
    );
}

#[test]
fn draft_view_streams_only_on_the_chapter_that_owns_the_job() {
    let mut app = test_app(Library::sample());
    let story_id = app.story_id();
    let first = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    let second = app.library.story(&story_id).unwrap().chapters[1].key.clone();
    let body_first = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&first)
        .unwrap()
        .body
        .clone();
    let body_second = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&second)
        .unwrap()
        .body
        .clone();
    let live_first = prose_draft("continue", "The wind changed", &body_first, None, None);
    app.draft_live = Some(LiveDraft {
        story_id: story_id.clone(),
        chapter_id: first.clone(),
        draft: live_first,
        guard_attempt: 0,
    });
    let stored_second = prose_draft("continue", "Another line.", &body_second, None, None);
    app.library
        .story_mut(&story_id)
        .unwrap()
        .chapter_mut(&second)
        .unwrap()
        .draft = Some(stored_second);
    let (job, _cancel, _tx) = fake_job(JobKind::Action(Action::Continue), &story_id, &first);
    app.job = Some(job);

    let first_chapter = app.library.story(&story_id).unwrap().chapter(&first).unwrap();
    let view_first = draft_view(
        app.job.as_ref(),
        app.draft_live.as_ref(),
        app.gen_run.as_ref(),
        first_chapter.draft.as_ref(),
        app.draft_error.as_deref(),
        &story_id,
        &first,
    );
    assert_eq!(
        view_first,
        DraftView {
            live: true,
            streaming: true,
            error: false
        }
    );
    let second_chapter = app.library.story(&story_id).unwrap().chapter(&second).unwrap();
    let view_second = draft_view(
        app.job.as_ref(),
        app.draft_live.as_ref(),
        app.gen_run.as_ref(),
        second_chapter.draft.as_ref(),
        app.draft_error.as_deref(),
        &story_id,
        &second,
    );
    assert_eq!(
        view_second,
        DraftView {
            live: false,
            streaming: false,
            error: false
        },
        "another chapter's stream must not show Stop here"
    );
}

#[test]
fn draft_view_keeps_a_generation_plan_and_its_error_on_its_own_chapter() {
    let (mut app, story_id, gen_chapter) = generated_app();
    let other = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    let body_other = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&other)
        .unwrap()
        .body
        .clone();
    let stored_other = prose_draft("continue", "Another line.", &body_other, None, None);
    app.library
        .story_mut(&story_id)
        .unwrap()
        .chapter_mut(&other)
        .unwrap()
        .draft = Some(stored_other);
    let (job, _cancel, _tx) = fake_job(
        JobKind::GenerateChapter {
            step: GenerateStep::Plan,
        },
        &story_id,
        &gen_chapter,
    );
    app.job = Some(job);

    let stored_gen = app
        .library
        .story(&story_id)
        .unwrap()
        .chapter(&gen_chapter)
        .unwrap()
        .draft
        .clone();
    let view_gen = draft_view(
        app.job.as_ref(),
        app.draft_live.as_ref(),
        app.gen_run.as_ref(),
        stored_gen.as_ref(),
        app.draft_error.as_deref(),
        &story_id,
        &gen_chapter,
    );
    assert_eq!(
        view_gen,
        DraftView {
            live: false,
            streaming: true,
            error: false
        },
        "the planning chapter keeps Stop reachable"
    );
    let stored = app.library.story(&story_id).unwrap().chapter(&other).unwrap();
    let view_other = draft_view(
        app.job.as_ref(),
        app.draft_live.as_ref(),
        app.gen_run.as_ref(),
        stored.draft.as_ref(),
        app.draft_error.as_deref(),
        &story_id,
        &other,
    );
    assert_eq!(
        view_other,
        DraftView {
            live: false,
            streaming: false,
            error: false
        },
        "another chapter must not appear to be generating"
    );

    // After the plan failed, the stored error belongs to the generated chapter only.
    app.job = None;
    app.draft_error = Some("The AI request failed.".to_string());
    let view_gen = draft_view(
        app.job.as_ref(),
        app.draft_live.as_ref(),
        app.gen_run.as_ref(),
        stored_gen.as_ref(),
        app.draft_error.as_deref(),
        &story_id,
        &gen_chapter,
    );
    assert_eq!(
        view_gen,
        DraftView {
            live: false,
            streaming: false,
            error: true
        }
    );
    let stored = app.library.story(&story_id).unwrap().chapter(&other).unwrap();
    let view_other = draft_view(
        app.job.as_ref(),
        app.draft_live.as_ref(),
        app.gen_run.as_ref(),
        stored.draft.as_ref(),
        app.draft_error.as_deref(),
        &story_id,
        &other,
    );
    assert_eq!(
        view_other,
        DraftView {
            live: false,
            streaming: false,
            error: false
        }
    );
}

#[test]
fn stopping_from_another_chapter_never_cancels_the_running_job() {
    let (mut app, story_id, gen_chapter) = generated_app();
    let other = app.library.story(&story_id).unwrap().chapters[0].key.clone();
    let (job, cancel, _tx) = fake_job(
        JobKind::GenerateChapter {
            step: GenerateStep::Plan,
        },
        &story_id,
        &gen_chapter,
    );
    app.job = Some(job);
    app.stop_draft(story_id.clone(), other.clone());
    assert!(!cancel.load(Ordering::Relaxed));
    assert!(app.job.is_some());

    let (job, cancel, _tx) = fake_job(JobKind::Action(Action::Continue), &story_id, &gen_chapter);
    app.job = Some(job);
    app.stop_draft(story_id.clone(), other.clone());
    assert!(!cancel.load(Ordering::Relaxed));
    assert!(app.job.is_some());

    let (job, cancel, _tx) =
        fake_job(JobKind::Action(Action::Brainstorm), &story_id, &gen_chapter);
    app.job = Some(job);
    app.stop_chat(story_id.clone(), other);
    assert!(!cancel.load(Ordering::Relaxed));
    assert!(app.job.is_some());

    // The owning chapter still stops its own prose request.
    let (job, cancel, _tx) = fake_job(JobKind::Action(Action::Continue), &story_id, &gen_chapter);
    app.job = Some(job);
    app.stop_draft(story_id.clone(), gen_chapter);
    assert!(cancel.load(Ordering::Relaxed));
    assert!(app.job.is_none());
}

fn close_request_frame(
    ctx: &eframe::egui::Context,
    app: &mut FolioApp,
) -> eframe::egui::FullOutput {
    let mut input = eframe::egui::RawInput::default();
    input
        .viewports
        .get_mut(&eframe::egui::ViewportId::ROOT)
        .expect("root viewport")
        .events
        .push(eframe::egui::ViewportEvent::Close);
    ctx.run(input, |ctx| app.handle_close_request(ctx))
}

fn viewport_commands(output: &eframe::egui::FullOutput) -> Vec<eframe::egui::ViewportCommand> {
    output
        .viewport_output
        .get(&eframe::egui::ViewportId::ROOT)
        .map(|viewport| viewport.commands.clone())
        .unwrap_or_default()
}

#[test]
fn a_close_request_with_unsaved_changes_saves_before_closing() {
    let dir = bin_dir("close-saves");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let library = Library::sample();
    let (_, mut store, _) = crate::model::Store::open(&dir);
    store.save(&library).expect("save the books");

    let mut app = test_app(library.clone());
    app.store = Some(store);
    app.cover_dir = Some(dir.clone());
    let story_key = app.library.stories[0].key.clone();
    app.library.stories[0].chapters[0]
        .body
        .push_str("\n\nAn edit before closing.");
    app.mark_dirty();

    let ctx = eframe::egui::Context::default();
    let output = close_request_frame(&ctx, &mut app);
    assert!(!app.dirty, "the close attempt saved the edit");
    let commands = viewport_commands(&output);
    assert!(
        !commands
            .iter()
            .any(|command| matches!(command, eframe::egui::ViewportCommand::CancelClose)),
        "a successful save lets the window close"
    );
    assert!(app.confirm.is_none());
    let saved = std::fs::read_to_string(
        dir.join("stories").join(format!("{story_key}.json")),
    )
    .expect("book file");
    assert!(saved.contains("An edit before closing."));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_save_keeps_the_window_open_and_offers_close_anyway() {
    let dir = bin_dir("close-fails");
    std::fs::create_dir_all(dir.join("stories")).expect("stories");
    let library = Library::sample();
    let (_, mut store, _) = crate::model::Store::open(&dir);
    store.save(&library).expect("save the books");

    let mut app = test_app(library.clone());
    app.store = Some(store);
    app.cover_dir = Some(dir.clone());
    app.library.stories[0].chapters[0]
        .body
        .push_str("\n\nAn edit that cannot be saved yet.");
    // Change a setting as well, so the blocked config write is actually due.
    app.library.settings.model = "another-model".to_string();
    app.mark_dirty();
    // Make the config write fail, as a file held open by another program would.
    std::fs::remove_file(dir.join("config.json")).expect("remove config");
    std::fs::create_dir(dir.join("config.json")).expect("block config");

    let ctx = eframe::egui::Context::default();
    let output = close_request_frame(&ctx, &mut app);
    let commands = viewport_commands(&output);
    assert!(
        commands
            .iter()
            .any(|command| matches!(command, eframe::egui::ViewportCommand::CancelClose)),
        "the window must stay open when the save failed"
    );
    assert!(app.dirty, "the edit is still unsaved");
    match &app.confirm {
        Some(Confirm::CloseUnsaved { error }) => {
            assert!(!error.trim().is_empty(), "the modal explains the failed save")
        }
        _ => panic!("the unsaved-close confirmation must open"),
    }

    // Repeating the close request stays on the dialog instead of looping.
    let output = close_request_frame(&ctx, &mut app);
    assert!(viewport_commands(&output)
        .iter()
        .any(|command| matches!(command, eframe::egui::ViewportCommand::CancelClose)));
    assert!(matches!(app.confirm, Some(Confirm::CloseUnsaved { .. })));

    // Choosing "Close anyway" discards explicitly and lets the next close through.
    let output = ctx.run(eframe::egui::RawInput::default(), |ctx| {
        app.close_discarding_unsaved(ctx);
    });
    assert!(!app.dirty);
    assert!(app.confirm.is_none());
    assert!(viewport_commands(&output)
        .iter()
        .any(|command| matches!(command, eframe::egui::ViewportCommand::Close)));

    let output = close_request_frame(&ctx, &mut app);
    assert!(
        !viewport_commands(&output)
            .iter()
            .any(|command| matches!(command, eframe::egui::ViewportCommand::CancelClose)),
        "no second prompt after an explicit close"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_screenshot_mode_close_is_left_alone() {
    let mut app = test_app(Library::sample());
    app.shot = Some(Shot {
        path: std::path::PathBuf::from("unused.png"),
        frames: 0,
        requested: false,
    });
    app.mark_dirty();

    let ctx = eframe::egui::Context::default();
    let output = close_request_frame(&ctx, &mut app);
    let commands = viewport_commands(&output);
    assert!(
        !commands
            .iter()
            .any(|command| matches!(command, eframe::egui::ViewportCommand::CancelClose)),
        "screenshot runs close without a prompt"
    );
    assert!(app.dirty, "the screenshot guard does not save or clean state");
    assert!(app.confirm.is_none());
}

/// Clicking a visible label in the export page, the way the author would.
fn click_export_label(ctx: &eframe::egui::Context, app: &mut FolioApp, label: &str) {
    use eframe::egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Vec2};
    let draw = |app: &mut FolioApp, events| {
        let input = RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1440.0, 900.0),
            )),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| app.ui_export_page(ctx))
    };
    let frame = draw(app, vec![]);
    let pos = frame
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            eframe::egui::Shape::Text(text) if text.galley.text() == label => {
                Some(text.pos + Vec2::splat(3.0))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("button {label} is not visible"));
    draw(app, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        draw(
            app,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
            }],
        );
    }
}

fn export_test_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("fenstead-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp export folder");
    dir
}

fn pdf_export_app(dir: &std::path::Path, name: &str) -> FolioApp {
    let mut app = test_app(Library::sample());
    app.export_kind = ExportKind::Pdf;
    app.export_name = name.to_string();
    app.export_dir = dir.display().to_string();
    app
}

/// The reported case: the old PDF is deleted after the question was shown and
/// the author still confirms Replace. The new file must be written.
#[test]
fn an_export_confirmed_after_deleting_the_old_pdf_writes_the_new_file() {
    let dir = export_test_dir("export-ui-delete");
    let target = dir.join("Draft.pdf");
    std::fs::write(&target, b"old pdf").expect("plant old pdf");
    let mut app = pdf_export_app(&dir, "Draft");
    let ctx = eframe::egui::Context::default();
    crate::theme::install(&ctx, crate::theme::Look::Paper, None);

    click_export_label(&ctx, &mut app, "Export");
    assert_eq!(app.export_existing, Some(vec!["Draft.pdf".to_string()]));
    assert_eq!(std::fs::read(&target).unwrap(), b"old pdf");

    std::fs::remove_file(&target).expect("delete old pdf before confirming");
    click_export_label(&ctx, &mut app, "Replace files");

    assert_eq!(app.export_existing, None);
    assert_eq!(app.export_existing_stamps, None);
    assert!(app.export_status.as_ref().is_some_and(|(ok, _)| *ok));
    assert!(target.is_file(), "the new PDF was not written");
    assert!(std::fs::read(&target).unwrap().starts_with(b"%PDF-1.4"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// If the file was replaced after the question, Replace must not silently
/// overwrite the new file. The same length is used on purpose so only the
/// content fingerprint can notice.
#[test]
fn a_file_changed_after_the_overwrite_question_is_not_overwritten() {
    let dir = export_test_dir("export-changed");
    let target = dir.join("Draft.pdf");
    std::fs::write(&target, b"old pdf").expect("plant old pdf");
    let mut app = pdf_export_app(&dir, "Draft");

    app.start_export();
    assert_eq!(app.export_existing, Some(vec!["Draft.pdf".to_string()]));
    std::fs::write(&target, b"new one").expect("replace with another file");

    app.export_story();
    let (ok, message) = app.export_status.clone().expect("status after replace");
    assert!(!ok);
    assert!(message.contains("changed"), "{message}");
    assert!(message.contains("Nothing was written"), "{message}");
    assert_eq!(std::fs::read(&target).unwrap(), b"new one");
    assert_eq!(app.export_existing, Some(vec!["Draft.pdf".to_string()]));

    app.export_story();
    assert!(app.export_status.as_ref().is_some_and(|(ok, _)| *ok));
    assert!(std::fs::read(&target).unwrap().starts_with(b"%PDF-1.4"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A chapter file that appears after the question must be listed before it
/// can be overwritten, while the file that was already confirmed stays put.
#[test]
fn a_new_file_after_the_overwrite_question_is_listed_again_first() {
    let dir = export_test_dir("export-new-file");
    let mut app = test_app(Library::sample());
    let story = app.library.stories[app.active_story].clone();
    app.export_kind = ExportKind::Chapters;
    app.export_name = "Draft".to_string();
    app.export_dir = dir.display().to_string();
    let targets = export_targets(&story, "Draft", &dir, ExportKind::Chapters);
    std::fs::write(&targets[0], b"first old").expect("plant first chapter");
    app.start_export();
    assert_eq!(
        app.export_existing,
        Some(vec!["Draft_01_The Tide Map.txt".to_string()])
    );
    std::fs::write(&targets[1], b"second foreign").expect("plant second chapter");

    app.export_story();
    let (ok, message) = app.export_status.clone().expect("status");
    assert!(!ok);
    assert!(message.contains("change"), "{message}");
    assert_eq!(std::fs::read(&targets[0]).unwrap(), b"first old");
    assert_eq!(std::fs::read(&targets[1]).unwrap(), b"second foreign");
    assert_eq!(
        app.export_existing,
        Some(vec![
            "Draft_01_The Tide Map.txt".to_string(),
            "Draft_02_A House With No Door.txt".to_string()
        ])
    );

    app.export_story();
    assert!(app.export_status.as_ref().is_some_and(|(ok, _)| *ok));
    assert_eq!(app.export_existing, None);
    for (index, target) in targets.iter().enumerate() {
        let text = std::fs::read_to_string(target).expect("chapter file");
        assert!(text.contains(&format!(
            "Chapter {} of {}",
            index + 1,
            story.chapters.len()
        )));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A typed ".pdf" is not doubled, and the same target is used for the
/// overwrite question and the write.
#[test]
fn a_typed_pdf_extension_still_targets_one_file() {
    let dir = export_test_dir("export-extension");
    let target = dir.join("Draft.pdf");
    std::fs::write(&target, b"old pdf").expect("plant old pdf");
    let mut app = pdf_export_app(&dir, "Draft.pdf");

    app.start_export();
    assert_eq!(app.export_existing, Some(vec!["Draft.pdf".to_string()]));
    std::fs::remove_file(&target).expect("delete old pdf");
    app.export_story();

    assert!(app.export_status.as_ref().is_some_and(|(ok, _)| *ok));
    assert!(target.is_file());
    assert!(!dir.join("Draft.pdf.pdf").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Opening Export from the tab must prepare the page for the current story
/// and drop a stale overwrite question from the previous visit.
#[test]
fn opening_export_from_the_tab_prepares_the_current_story() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Vec2};
    let mut app = test_app(Library::sample());
    app.active_story = 1;
    app.page = Page::Write;
    app.export_name = "Old name".to_string();
    app.export_existing = Some(vec!["Old name.pdf".to_string()]);
    app.export_status = Some((true, "old status".to_string()));
    let ctx = egui::Context::default();
    crate::theme::install(&ctx, crate::theme::Look::Paper, None);

    let draw = |app: &mut FolioApp, events| {
        let input = RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1440.0, 900.0),
            )),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| app.ui_tabs(ctx))
    };
    let frame = draw(&mut app, vec![]);
    let pos = frame
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "Export" => {
                Some(text.pos + Vec2::splat(3.0))
            }
            _ => None,
        })
        .expect("Export tab is visible");
    draw(&mut app, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        draw(
            &mut app,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
            }],
        );
    }

    assert_eq!(app.page, Page::Export);
    assert_eq!(app.export_name, app.library.stories[1].title);
    assert_eq!(app.export_existing, None);
    assert_eq!(app.export_existing_stamps, None);
    assert_eq!(app.export_status, None);
}

/// A PDF held open without sharing must give the normal write error and keep
/// the old bytes; after the handle closes, the retry writes the new PDF.
#[cfg(windows)]
#[test]
fn a_locked_pdf_reports_the_write_error_and_keeps_the_old_file() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = export_test_dir("export-locked");
    let target = dir.join("Draft.pdf");
    std::fs::write(&target, b"old pdf").expect("plant old pdf");
    let held = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(&target)
        .expect("lock old pdf");
    let mut app = pdf_export_app(&dir, "Draft");
    app.start_export();
    assert_eq!(app.export_existing, Some(vec!["Draft.pdf".to_string()]));

    app.export_story();
    let (ok, message) = app.export_status.clone().expect("write error");
    assert!(!ok, "a locked file cannot be written");
    assert!(message.contains("Could not write"), "{message}");
    assert!(message.contains("Draft.pdf"), "{message}");
    drop(held);
    assert_eq!(std::fs::read(&target).unwrap(), b"old pdf");

    app.start_export();
    assert_eq!(app.export_existing, Some(vec!["Draft.pdf".to_string()]));
    app.export_story();
    assert!(app.export_status.as_ref().is_some_and(|(ok, _)| *ok));
    assert!(std::fs::read(&target).unwrap().starts_with(b"%PDF-1.4"));
    let _ = std::fs::remove_dir_all(&dir);
}
