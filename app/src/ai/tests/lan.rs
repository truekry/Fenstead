//! Integration tests against a real OpenAI-compatible endpoint.
//!
//! The tests are marked `#[ignore]`, so the normal run stays offline and
//! deterministic. To run them, point `FOLIO_LAN_URL` at any endpoint – a local
//! KoboldCpp, LM Studio, Ollama or a remote service – and include the ignored
//! tests:
//!
//! ```text
//! FOLIO_LAN_URL=http://localhost:1234/v1 cargo test -- --include-ignored --test-threads=1
//! ```
//!
//! `FOLIO_LAN_MODEL` and `FOLIO_LAN_API_KEY` are optional. Without a model name
//! the endpoint's loaded model answers.

use super::*;

/// The endpoint from the environment. A missing `FOLIO_LAN_URL` panics with the
/// one line that says how to set it.
fn lan_settings() -> AiSettings {
    let Ok(base_url) = std::env::var("FOLIO_LAN_URL") else {
        panic!(
            "set FOLIO_LAN_URL to an OpenAI-compatible endpoint, \
             for example http://localhost:1234/v1"
        );
    };
    AiSettings {
        base_url,
        api_key: std::env::var("FOLIO_LAN_API_KEY").unwrap_or_default(),
        model: std::env::var("FOLIO_LAN_MODEL").unwrap_or_default(),
        ..Default::default()
    }
}

/// The model list, the context window it reports, and one short answer.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_endpoint_reports_its_window() {
    let settings = lan_settings();
    let models = list_models(&settings).expect("models from the endpoint");
    assert!(
        !models.names.is_empty(),
        "the endpoint should list at least one model"
    );
    if let Some(limit) = models.context_limit {
        assert!(limit > 0, "a reported context window must be positive");
    }
    let reply =
        request_with_target(&settings, "Answer with one word: ready?", &[], "", 0).expect("reply");
    assert!(!reply.trim().is_empty());
}

/// The lamp's own connection check against the endpoint.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_lamp_finds_the_endpoint_and_its_model() {
    let settings = lan_settings();
    let message = test_endpoint(&settings).expect("the lamp's connection check");
    assert!(message.contains("Connected (HTTP"), "{message}");
    assert!(message.contains("model"), "{message}");
    let models = list_models(&settings).expect("models from the endpoint");
    assert!(!models.names.is_empty());
    if let Some(limit) = models.context_limit {
        assert!(limit > 0, "the endpoint should report a usable window");
    }
}

/// A steering note has to reach the real model and be followed.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn steering_on_the_lan_endpoint_shapes_the_reply() {
    let settings = lan_settings();
    let library = Library::sample();
    let story = &library.stories[0];
    let mut chapter = story.chapters[1].clone();
    chapter.steering =
        "Mira finds a brass key inside the teacup, and the storm breaks over the harbour."
            .to_string();
    let prompt = chat_prompt(story, &chapter, Action::Continue, "", "", &settings);
    assert!(
        prompt.contains("STEERING"),
        "the note must reach the prompt"
    );
    let mut reply = request_with_target(&settings, &prompt, &[], "", 120).expect("reply");
    // A local model occasionally falls into a special-token loop. Ask once
    // more before treating that as a steering failure.
    if reply.split_whitespace().count() <= 20
        || !(reply.to_lowercase().contains("key") || reply.to_lowercase().contains("storm"))
    {
        reply = request_with_target(&settings, &prompt, &[], "", 120).expect("retry reply");
    }
    let lower = reply.to_lowercase();
    assert!(
        reply.split_whitespace().count() > 20,
        "the reply was too short: {reply}"
    );
    assert!(
        lower.contains("key") || lower.contains("storm"),
        "the reply ignored the note: {reply}"
    );
}

/// The lorebook pass against the real model.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_lore_pass_proposes_a_fitting_entry() {
    let mut settings = lan_settings();
    // The app lowers the temperature for a lore pass so the model records
    // facts instead of inventing prose; the test has to do the same.
    settings.temperature = 0.3;
    let library = Library::sample();
    let story = &library.stories[0];
    let passage = "At the end of the pier, Wren Okafor lit the second lantern. It burned green, the way the old maps said the Hollow Lanterns burn when someone is being remembered.";
    let prompt = lore_prompt(story, passage);
    assert!(prompt.contains("Wren Okafor"));
    let reply = request_with_target(&settings, &prompt, &[], "", 0).expect("reply");
    let suggestion = parse_lore_reply(&reply, story);
    assert!(
        suggestion.well_formed,
        "the model ignored the labels: {reply}"
    );
    assert!(!suggestion.text.trim().is_empty(), "no facts: {reply}");
    assert!(
        suggestion.target.is_some() || !suggestion.name.trim().is_empty(),
        "the model should have named an entry: {reply}"
    );
}

/// The proofreader against the real model.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_proofreader_corrects_a_paragraph() {
    let settings = lan_settings();
    let cancel = AtomicBool::new(false);
    let paragraph = "She walk to the harbour every morning, and the see was quiet.";
    let reply = proofread_paragraph(&settings, paragraph, &cancel).expect("reply");
    let lower = reply.to_lowercase();
    assert!(
        lower.contains("walks") || lower.contains("walked"),
        "the verb was not corrected: {reply}"
    );
    assert!(
        lower.contains("sea"),
        "the misspelling was not corrected: {reply}"
    );
    assert!(
        !lower.contains("proofread") && !lower.contains("corrected paragraph"),
        "the reply must be only the paragraph: {reply}"
    );
}

/// The block-wise pipeline against the real model: every block is summarized
/// in turn, then the combined summary is rewritten as one text.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_block_summary_pipeline_returns_one_text() {
    let mut settings = lan_settings();
    settings.temperature = 0.3;
    let library = Library::sample();
    let story = &library.stories[0];
    let chapter = &story.chapters[0];
    let mut body = String::new();
    for part in story.chapters.iter().take(3) {
        body.push_str(part.body.trim());
        body.push_str("\n\n");
    }
    body.push_str(chapter.body.trim());
    body.push_str("\n\n");
    let blocks = summary_blocks(&body, SUMMARY_BLOCK_WORDS);
    assert!(
        blocks.len() > 1,
        "the fixture must need more than one block"
    );

    let cancel = AtomicBool::new(false);
    let mut parts = Vec::new();
    for (index, range) in blocks.iter().enumerate() {
        let prompt = summary_block_prompt(
            story,
            chapter,
            &body[range.clone()],
            index,
            blocks.len(),
            &settings,
            None,
            &[],
        );
        let mut reply = stream_with_target(
            &settings,
            &prompt,
            &[],
            "",
            None,
            summary_block_words(&settings),
            true,
            &cancel,
            &mut |_: &str| {},
        );
        if reply
            .as_ref()
            .map(|reply| reply.text.trim().is_empty())
            .unwrap_or(true)
        {
            reply = stream_with_target(
                &settings,
                &prompt,
                &[],
                "",
                None,
                summary_block_words(&settings),
                true,
                &cancel,
                &mut |_: &str| {},
            );
        }
        let reply = reply.expect("block summary");
        let (text, _) = complete_summary(&reply.text);
        assert!(!text.trim().is_empty(), "block {index} had no text");
        parts.push(text);
    }

    let combined = parts.join("\n\n");
    let (merge_min, merge_max) = summary_range(body.split_whitespace().count(), &settings);
    let prompt = summary_merge_prompt(&combined, merge_min, merge_max);
    let mut reply = stream_with_target(
        &settings,
        &prompt,
        &[],
        "",
        None,
        merge_max,
        true,
        &cancel,
        &mut |_: &str| {},
    );
    if reply
        .as_ref()
        .map(|reply| reply.text.trim().is_empty())
        .unwrap_or(true)
    {
        reply = stream_with_target(
            &settings,
            &prompt,
            &[],
            "",
            None,
            merge_max,
            true,
            &cancel,
            &mut |_: &str| {},
        );
    }
    let reply = reply.expect("merge reply");
    let (text, _) = complete_summary(&reply.text);
    // This test checks the plumbing: every block gets its own answer and the
    // merge sees the combined text. The wording itself is the model's job and
    // is deliberately not asserted here.
    assert!(!text.trim().is_empty(), "the merged summary was empty");
}

/// The summary word target against the real model: a 90-word target must not
/// come back as a 300-word retelling, and the app-side trim must land at a
/// finished sentence inside the 20% tolerance.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_summary_respects_the_word_target() {
    let mut settings = lan_settings();
    settings.temperature = 0.3;
    let library = Library::sample();
    let story = &library.stories[0];
    let chapter = &story.chapters[0];
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assistant_chapter.txt");
    let Ok(body) = std::fs::read_to_string(&fixture) else {
        eprintln!("skipped: local fixture tests/assistant_chapter.txt is not in the repo");
        return;
    };
    let passage = body.trim();
    let prompt = summary_block_prompt(story, chapter, passage, 0, 1, &settings, None, &[]);
    let reply = request_with_target(&settings, &prompt, &[], "", 90).expect("summary reply");
    let (text, _) = complete_summary(&reply);
    let raw_words = text.split_whitespace().count();
    let (trimmed, changed) = trim_to_target(&text, 90);
    let words = trimmed.split_whitespace().count();
    println!("raw summary: {raw_words} words; trimmed: {words} words (changed: {changed})");
    println!("SUMMARY: {trimmed}");
    assert!(!trimmed.trim().is_empty(), "the summary was empty: {reply}");
    assert!(
        words <= 90 + 90 / 5,
        "a 90-word target must land within +20%, got {words}: {trimmed}"
    );
    assert!(
        trimmed.ends_with('.') || trimmed.ends_with('!') || trimmed.ends_with('?'),
        "the trim must end on a sentence: {trimmed}"
    );
}

/// The rewrite instruction against the real model. The passage used in the
/// failed acceptance run must no longer come back word for word.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_rewrite_does_not_echo_the_passage() {
    let settings = lan_settings();
    let library = Library::sample();
    let story = &library.stories[0];
    let chapter = &story.chapters[1];
    let passage = "The sea was very beautiful in the last light, and Mira stood at the window for a long time without moving.";
    let prompt = chat_prompt(story, chapter, Action::Rewrite, "", passage, &settings);
    let reply = request_with_target(&settings, &prompt, &[], "", 0).expect("rewrite reply");
    let reply = reply.trim();
    println!("rewrite: {reply}");
    assert!(!reply.is_empty(), "the rewrite was empty");
    let same = reply
        .split_whitespace()
        .map(|word| {
            word.trim_matches(|ch: char| !ch.is_alphanumeric())
                .to_lowercase()
        })
        .zip(passage.split_whitespace().map(|word| {
            word.trim_matches(|ch: char| !ch.is_alphanumeric())
                .to_lowercase()
        }))
        .filter(|(a, b)| a == b)
        .count();
    let longest = reply
        .split_whitespace()
        .count()
        .max(passage.split_whitespace().count());
    assert!(
        same * 100 / longest < 95,
        "the model repeated the passage: {reply}"
    );
}

/// The merge pass against the real model: the combined block summaries must
/// become one text near the whole-chapter target, not a second retelling.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_merge_stays_near_its_target() {
    let mut settings = lan_settings();
    settings.temperature = 0.2;
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assistant_chapter.txt");
    let body = std::fs::read_to_string(&fixture).expect("the chapter fixture");
    let parts: Vec<&str> = body
        .trim()
        .split("\n\n")
        .filter(|part| !part.trim().is_empty())
        .take(8)
        .collect();
    let combined = parts.join("\n\n");
    let (min_words, max_words) = summary_range(combined.split_whitespace().count(), &settings);
    let prompt = summary_merge_prompt(&combined, min_words, max_words);
    let reply = request_with_target(&settings, &prompt, &[], "", max_words).expect("merge reply");
    let (text, _) = complete_summary(&reply);
    let (trimmed, changed) = trim_to_target(&text, max_words);
    let words = trimmed.split_whitespace().count();
    println!(
        "combined: {} words; range {min_words}..{max_words}; merge raw: {} words; trimmed: {words} words (changed: {changed})",
        combined.split_whitespace().count(),
        text.split_whitespace().count()
    );
    println!("MERGED: {trimmed}");
    assert!(words > 0, "the merge was empty: {reply}");
    assert!(
        words <= max_words as usize + max_words as usize / 5,
        "a {max_words}-word ceiling must land within +20%, got {words}"
    );
}

/// The exact case from the author's feedback: an explicitly requested new
/// character must become an INVENT proposal with a real name and invented
/// facts, not a LORE block full of MISSING.
#[test]
#[ignore = "needs FOLIO_LAN_URL"]
fn the_lan_assistant_invents_a_requested_character() {
    let settings = lan_settings();
    let library = Library::sample();
    let story = &library.stories[0];
    let chapter = &story.chapters[1];
    let ask = "Invent a name, personality and appearance for a new character: Tim's mother. \
               She is female and old enough to be the mother of 16-year-old Tim. \
               Add her to the lorebook as a new entry.";
    assert!(asks_for_invention(ask));
    let prompt = chat_prompt(story, chapter, Action::Brainstorm, ask, "", &settings);
    let reply = request_with_target(&settings, &prompt, &[], "", 300).expect("invent reply");
    println!("ASSISTANT REPLY:\n{reply}");
    let parsed = parse_assistant_reply(&reply, story, ask);
    let Some(AssistantAction::Invent(suggestion)) = parsed.action else {
        panic!("expected an INVENT block, got {:?}\n{reply}", parsed.action);
    };
    assert!(suggestion.invented);
    assert_eq!(suggestion.target, None);
    let name = suggestion.name.trim();
    assert!(name.chars().count() >= 2, "the name was empty: {reply}");
    let lower = name.to_lowercase();
    assert!(
        !lower.contains("mother") && !lower.contains("mutter") && !lower.contains("tim"),
        "the model used the relation as the name: {name}"
    );
    let words = suggestion.text.split_whitespace().count();
    assert!(
        words >= 20,
        "the invented entry is too thin ({words} words): {}",
        suggestion.text
    );
    assert!(
        !parsed.prose.contains("[["),
        "markers leaked: {}",
        parsed.prose
    );
}

#[test]
fn mock_endpoint_round_trip() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock address");
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        // Consume the whole request before answering. Closing a Windows socket
        // with unread request bytes can reset the connection and lose the reply.
        let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
        let mut request_line = String::new();
        reader.read_line(&mut request_line).expect("request line");
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            if line == "\r\n" || line == "\n" {
                break;
            }
            if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                content_length = value.trim().parse().unwrap_or(0);
            }
        }
        let mut body = vec![0u8; content_length];
        let _ = reader.read_exact(&mut body);
        assert!(request_line.contains("POST /v1/chat/completions"));
        let request: Value = serde_json::from_slice(&body).expect("request json");
        let messages = request["messages"].as_array().expect("messages");
        assert_eq!(messages.len(), 4, "system, two turns, prompt");
        assert_eq!(messages[0]["role"], "system");
        assert!(
            messages[0]["content"]
                .as_str()
                .unwrap_or_default()
                .contains("EARLIER IN THIS CONVERSATION"),
            "the condensed memory must reach the system prompt"
        );
        assert_eq!(messages[1]["role"], "user");
        assert_eq!(messages[1]["content"], "What is behind the wall?");
        assert_eq!(messages[2]["role"], "assistant");
        assert_eq!(messages[2]["content"], "A corridor of warm stones.");
        assert_eq!(messages[3]["role"], "user");
        assert!(
            messages[3]["content"]
                .as_str()
                .unwrap_or_default()
                .contains("Continue the scene."),
            "the prompt travels as the last user turn"
        );
        let body =
            r#"{"choices":[{"message":{"role":"assistant","content":"The bell answered."}}]}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    });
    let settings = AiSettings {
        base_url: format!("http://{address}/v1"),
        api_key: "test-key".to_string(),
        model: "mock".to_string(),
        ..Default::default()
    };
    let history = vec![
        ChatMessage {
            role: "user".to_string(),
            text: "What is behind the wall?".to_string(),
            demo: false,
        },
        ChatMessage {
            role: "assistant".to_string(),
            text: "A corridor of warm stones.".to_string(),
            demo: false,
        },
    ];
    let reply = request_with_target(
        &settings,
        "Continue the scene.",
        &history,
        "The bell answered twice.",
        0,
    )
    .expect("mock reply");
    assert_eq!(reply, "The bell answered.");
    worker.join().expect("mock server finished");
}

/// Synthetic German workflow. No library, manuscript files or credentials are read.
#[test]
#[ignore = "requires a local FOLIO_LAN_URL with a reported context"]
fn german_lan_memory_and_lore() {
    german_workflow(false);
}

#[test]
#[ignore = "requires FOLIO_LAN_URL and at least 32K context"]
fn german_lan_long_chapter() {
    german_workflow(true);
}

fn german_workflow(long: bool) {
    let mut settings = lan_settings();
    let models = list_models(&settings).expect("model discovery");
    settings.context_limit = models.context_limit.expect("reported context");
    println!(
        "model={:?} context={}",
        models.names, settings.context_limit
    );
    assert!(settings.context_limit >= 8192);
    if long {
        assert!(settings.context_limit >= 32768);
    }
    settings.summary_block_size = 1000;
    let mut story = Library::sample().stories.remove(0);
    story.title = "Das verriegelte Wehr".into();
    story.premise = "Eine Schleusenwärterin untersucht einen Sabotageversuch.".into();
    story.lore.clear();
    story.chapters.truncate(1);
    story.chapters[0].title = "Die Nacht am Wehr".into();
    story.chapters[0].summary.clear();
    let intro="Am 17. Oktober übernahm Jule Fenn die Nachtwache am Nordwehr. Die Schleusenwärterin wurde von der Mannschaft nur Silberfink genannt. Ihr Erkennungszeichen war ein rotes Halstuch. Sie bewahrte den Messingschlüssel in ihrer linken Stiefeltasche auf.";
    let mut body = intro.to_owned();
    for (i, place) in [
        "Steg",
        "Pumpenhaus",
        "Wartungsweg",
        "Balkon",
        "Hof",
        "Anleger",
        "Brückenkopf",
        "Garten",
        "Kanal",
        "Tunnel",
        "Speicher",
        "Vorplatz",
        "Zaun",
        "Bootsschuppen",
        "Damm",
        "Kran",
        "Pegel",
        "Wasserturm",
        "Kai",
        "Leuchtturm",
        "Schuppen",
        "Eingang",
        "Uferweg",
        "Bahndamm",
    ]
    .iter()
    .enumerate()
    {
        let sound = [
            "das Plätschern des Wassers",
            "der Wind in den Pappeln",
            "ein leises Knacken im Gebälk",
            "das Klappern loser Fensterläden",
        ][i % 4];
        body.push_str(&format!("\n\nAm {place} blieb Jule eine Weile stehen. Sie wartete, bis sich ihre Augen an die Dunkelheit gewöhnt hatten. Erst da fiel ihr auf, wie deutlich {sound} zu hören war. In dieser Nacht schien jedes Geräusch von weit her über das Wasser zu kommen. Sie zog den Kragen hoch und ging langsam weiter."));
        if i == 10 {
            body.push_str(" Unter einer Bohle entdeckte Jule den versiegelten Brief mit der Nummer 731. Sie durfte ihn erst bei Sonnenaufgang öffnen.");
        }
        if i == 19 {
            body.push_str(" Um 03:40 Uhr brach das Sicherungsseil. Jule sperrte die Schleuse und übergab den Messingschlüssel an den Lotsen Oskar Reet.");
        }
    }
    if long {
        for place in [
            "Werkstatt",
            "Werft",
            "Halle",
            "Kammer",
            "Mühle",
            "Schmiede",
            "Kapelle",
            "Küche",
            "Schule",
            "Fähre",
            "Wache",
            "Brücke",
            "Schleuse",
            "Bucht",
            "Insel",
            "Landstraße",
            "Bahnstation",
            "Poststelle",
            "Bäckerei",
            "Druckerei",
            "Ziegelei",
            "Brauerei",
            "Molkerei",
            "Fabrik",
            "Zentrale",
            "Hütte",
            "Anlegestelle",
            "Scheune",
            "Gärtnerei",
            "Herberge",
            "Apotheke",
            "Töpferei",
            "Turnhalle",
            "Baustelle",
            "Kirche",
            "Einfahrt",
        ] {
            body.push_str(&format!("\n\nVor der {place} prüfte Jule noch einmal den Funkempfang. Sie drückte die Sendetaste und lauschte auf eine Antwort. Nichts war zu hören. Sie stellte die Lautstärke höher, hob das Gerät über den Kopf und versuchte es erneut. Wieder blieb es still. Sie vermerkte den Ort auf ihrer Karte und setzte die Suche fort."));
            if place == "Brücke" {
                body.push_str(" Dort entdeckte sie den verschwundenen Funkkoffer mit der Seriennummer 8452. Die Batterie fehlte.");
            }
        }
    }
    body.push_str(" Auf dem Rückweg sah Jule die frisch durchtrennte Telefonleitung. Der Brief blieb ungeöffnet. Wer das Seil zerschnitten hatte, blieb unbekannt.");
    story.chapters[0].body = body.clone();
    let blocks = summary_blocks(&body, summary_block_size(&settings));
    println!(
        "words={} blocks={}",
        body.split_whitespace().count(),
        blocks.len()
    );
    if long {
        assert!(blocks.len() >= 4);
    } else {
        assert_eq!(blocks.len(), 2);
    }
    let send =
        |tag: &str, prompt: String, system: Option<&str>, words: u32, temp: f32, cont: bool| {
            let mut cfg = settings.clone();
            cfg.temperature = cfg.temperature.min(temp);
            if system == Some(SUMMARY_SYSTEM_PROMPT) {
                cfg.max_tokens = cfg.max_tokens.max(target_reply_tokens(words));
            }
            let messages = messages_for(&prompt, &[], "", system);
            println!(
                "{tag} prompt_bytes={} room={:?}",
                prompt.len(),
                message_room(&cfg, &messages)
            );
            let reply = stream_with_target(
                &cfg,
                &prompt,
                &[],
                "",
                system,
                words,
                cont,
                &AtomicBool::new(false),
                &mut |_: &str| {},
            )
            .expect("model reply");
            println!(
                "{tag} words={} truncated={}\n{}",
                reply.text.split_whitespace().count(),
                reply.truncated,
                reply.text
            );
            reply
        };
    let mut parts = Vec::new();
    let mut complete = true;
    for (i, r) in blocks.iter().enumerate() {
        let p = summary_block_prompt(
            &story,
            &story.chapters[0],
            &body[r.clone()],
            i,
            blocks.len(),
            &settings,
            None,
            &parts,
        );
        let reply = send(
            "BLOCK",
            p,
            Some(SUMMARY_SYSTEM_PROMPT),
            summary_block_words(&settings),
            0.3,
            true,
        );
        complete &= !reply.truncated;
        parts.push(complete_summary(&reply.text).0);
    }
    let (min, max) = summary_range(body.split_whitespace().count(), &settings);
    let combined = parts.join("\n\n");
    let reply = send(
        "MERGE",
        summary_merge_prompt(&combined, min, max),
        Some(SUMMARY_SYSTEM_PROMPT),
        max,
        0.2,
        true,
    );
    let merged = complete_summary(&reply.text).0;
    for fact in [
        "Jule",
        "Silberfink",
        "Nordwehr",
        "17",
        "731",
        "03:40",
        "Oskar",
        "Reet",
    ] {
        println!(
            "marker {fact} block={} merge={}",
            combined.contains(fact),
            merged.contains(fact)
        );
    }
    story.chapters[0].summary = merged.clone();
    let ask="Lege im Lorebook einen Eintrag für Jule Fenn aus diesem Kapitel an. Übernimm ihren Rufnamen als Alias, passende Triggerwörter, Beruf und Erkennungszeichen.";
    let chat = |story: &Story, ask: &str| {
        let p = chat_prompt(
            story,
            &story.chapters[0],
            Action::Brainstorm,
            ask,
            "",
            &settings,
        );
        let r = send(
            "CHAT",
            p,
            None,
            Action::Brainstorm.kind().words(&settings.prompts),
            settings.temperature,
            true,
        );
        parse_assistant_reply(&r.text, story, ask)
    };
    let created = chat(&story, ask);
    println!("CREATE {:?}", created.action);
    let mut creation_ok = false;
    if let Some(AssistantAction::Lore(ref item)) = created.action {
        creation_ok = matches!(apply_lore_suggestion(&mut story, item), Some((_, true)));
        let _ = apply_lore_suggestion(&mut story, item);
        println!("CREATE repeated count={}", story.lore.len());
    }
    let selection=send("SELECTION",lore_prompt(&story,intro),Some("Extract one factual lore record from the supplied passage. Follow the requested field labels exactly. Never continue the story."),320,0.3,false);
    println!(
        "SELECTION parsed {:?}",
        parse_lore_reply(&selection.text, &story)
    );
    let selected = parse_lore_reply(&selection.text, &story);
    let selection_result = apply_lore_suggestion(&mut story, &selected);
    let snapshot = serde_json::to_string(&story.lore).unwrap();
    let _ = apply_lore_suggestion(&mut story, &selected);
    println!(
        "SELECTION saved={selection_result:?} count={}",
        story.lore.len()
    );
    assert_eq!(snapshot, serde_json::to_string(&story.lore).unwrap());
    let before = story.lore.first().cloned().expect("lore entry");
    story.chapters[0].body="Silberfink zeigte den anderen ihre neue silberne Taschenuhr. Auf dem Deckel stand die Gravur Komet 47. Seit dem Unfall nannte die Mannschaft sie auch Uhrenfuchs.".into();
    story.chapters[0].summary.clear();
    let update=chat(&story,"Aktualisiere den bestehenden Lorebook-Eintrag für Silberfink mit den neuen Fakten aus dem Kapitel. Ergänze den neuen Spitznamen als Alias und die Gravur als Trigger.");
    println!("UPDATE {:?}", update.action);
    let mut updated = false;
    if let Some(AssistantAction::Lore(item)) = update.action {
        updated = matches!(apply_lore_suggestion(&mut story, &item), Some((_, false)));
        let saved = serde_json::to_string(&story.lore).unwrap();
        let _ = apply_lore_suggestion(&mut story, &item);
        assert_eq!(serde_json::to_string(&story.lore).unwrap(), saved);
    }
    println!("FINAL {}", serde_json::to_string(&story.lore).unwrap());
    assert!(matches!(selection_result, Some((_, false))));
    assert!(creation_ok && updated && complete && !reply.truncated);
    assert_eq!(story.lore.len(), 1);
    let entry = &story.lore[0];
    assert_eq!(entry.key, before.key);
    assert!(entry.description.starts_with(&before.description));
    assert!(
        entry.description.contains("47")
            && entry.aliases.contains("Silberfink")
            && entry.aliases.contains("Uhrenfuchs")
    );
    assert!(entry.triggers.contains("47") && !before.triggers.is_empty());
    assert_eq!(entry.category, "Character");
    assert!(!entry.aliases.contains("Messingschlüssel") && !entry.aliases.contains("Halstuch"));
    assert!(!entry.description.contains("wegen ihres roten Halstuchs"));
    assert!(parts.iter().all(|p| german_prose(p)));
    assert!(
        german_prose(&merged)
            && merged.contains("Silberfink")
            && merged.contains("03:40")
            && merged.contains("Nordwehr")
    );
    let lower = merged.to_lowercase();
    assert!(lower.contains("sonnenaufgang") || lower.contains("sonne auf"));
    assert!(
        has_unresolved(&merged)
            && (lower.contains("wer ") || lower.contains("täter") || lower.contains("urheber"))
            && lower.contains("seil")
    );
    if long {
        assert!(merged.contains("8452"));
    }
    assert!(merged.contains("731") && merged.contains("Oskar") && merged.contains("Jule"));
}

/// Real KoboldCpp response replayed offline through the save path.
#[test]
fn replay_decorated_lan_target_must_not_duplicate() {
    let mut story = Library::sample().stories.remove(0);
    story.lore.clear();
    let first=parse_lore_reply("TARGET: Jule Fenn\nCATEGORY: Character\nALIASES: Silberfink\nTRIGGERS: Messingschlüssel, rotes Halstuch\nMISSING: körperliche Beschreibung, Alter\nTEXT: Schleusenwärterin am Nordwehr. Trägt ein rotes Halstuch als Erkennungszeichen. Bewahrt den Messingschlüssel in ihrer linken Stiefeltasche auf.",&story);
    assert_eq!(
        apply_lore_suggestion(&mut story, &first),
        Some(("Jule Fenn".into(), true))
    );
    let item=parse_lore_reply("TARGET: Jule Fenn [Character]\nNAME: \nCATEGORY: \nALIASES: \nTRIGGERS: \nTEXT: Jule Fenn übernimmt am 17. Oktober die Nachtwache am Nordwehr. Die Mannschaft nennt sie nur Silberfink. Ihr Erkennungszeichen ist ein rotes Halstuch. Sie bewahrt den Messingschlüssel in ihrer linken Stiefeltasche auf.",&story);
    for _ in 0..2 {
        let result = apply_lore_suggestion(&mut story, &item);
        println!("save={result:?} count={}", story.lore.len());
    }
    assert_eq!(story.lore.len(), 1);
}
