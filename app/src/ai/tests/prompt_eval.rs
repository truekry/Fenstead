//! Manual live evaluation of the real prompt recipes against an endpoint.
//!
//! Ignored on purpose. Point `FOLIO_LAN_URL` at an OpenAI-compatible server
//! and run one or more scenarios serially:
//!
//! ```text
//! FOLIO_LAN_URL=http://localhost:5001/v1 cargo test ai::tests::prompt_eval \
//!   -- --ignored --nocapture --test-threads=1
//! FOLIO_EVAL_SCENARIOS=continue,rewrite ...
//! ```
//!
//! All text here is synthetic and never reads a library or user data.

use super::*;
use crate::model::Library;
use std::sync::atomic::AtomicBool;

const JULE_SUMMARY: &str = "Am 17. Oktober übernahm Jule Fenn die Nachtwache am Nordwehr. Die Mannschaft nennt sie Silberfink; ihr Erkennungszeichen ist ein rotes Halstuch. Sie bewahrt den Messingschlüssel in ihrer linken Stiefeltasche auf. Um 03:40 Uhr riss das Sicherungsseil. Jule sperrte die Schleuse und übergab den Messingschlüssel an den Lotsen Oskar Reet. Wer das Seil durchtrennt hatte, blieb unbekannt.";

const CHAPTER_BODY: &str = "Jule ging über den Steg. Es war dunkel und nass. Sie hörte das Wasser. Dann ging sie weiter zum Pumpenhaus.\n\nUnter einer Bohle vor dem Pumpenhaus entdeckte sie den versiegelten Brief mit der Nummer 731. Auf dem Umschlag stand in blauer Tinte: Erst bei Sonnenaufgang öffnen. Sie durfte ihn nicht eher aufbrechen.\n\nIm Wärterhaus lag das Wachbuch offen auf dem Tisch. Die letzte Eintragung stammte von Oskar Reet. Der Lotse hatte um 03:40 Uhr vermerkt, dass das Sicherungsseil gerissen war. Daneben stand eine Frage ohne Unterschrift: Wer hat die Telefonleitung durchtrennt?\n\nJule prüfte die Schleuse. Das Wasser stand ruhig, doch am Damm fehlten zwei Bohlen. Sie hörte ein leises Knacken im Gebälk und wartete, bis die Dunkelheit sich lichtete. Dann zog sie die Laterne tiefer und ging zum Anleger.\n\nAuf dem Rückweg sah Jule die frisch durchtrennte Telefonleitung. Der Brief blieb ungeöffnet. Wer das Seil zerschnitten hatte, blieb unbekannt.";

const WEAK_PARAGRAPH: &str = "Jule ging über den Steg. Es war dunkel und nass. Sie hörte das Wasser. Dann ging sie weiter zum Pumpenhaus.";
const PLAIN_PARAGRAPH: &str = "Unter einer Bohle vor dem Pumpenhaus entdeckte sie den versiegelten Brief mit der Nummer 731. Auf dem Umschlag stand in blauer Tinte: Erst bei Sonnenaufgang öffnen. Sie durfte ihn nicht eher aufbrechen.";

fn live_settings() -> AiSettings {
    let base_url = std::env::var("FOLIO_LAN_URL").expect("set FOLIO_LAN_URL to an OpenAI-compatible endpoint");
    let mut settings = AiSettings {
        base_url,
        api_key: std::env::var("FOLIO_LAN_API_KEY").unwrap_or_default(),
        model: std::env::var("FOLIO_LAN_MODEL").unwrap_or_default(),
        ..Default::default()
    };
    if let Ok(models) = list_models(&settings) {
        if let Some(limit) = models.context_limit {
            settings.context_limit = limit;
        }
    }
    settings
}

fn chapter_with(key: &str, title: &str, body: &str, summary: &str) -> Chapter {
    let mut chapter = crate::model::chapter(0, title, body, summary, if summary.is_empty() { "" } else { "ai" });
    chapter.key = key.to_string();
    chapter
}

fn entry(key: &str, name: &str, category: &str, aliases: &str, triggers: &str, description: &str) -> LoreEntry {
    let mut item = crate::model::lore(0, name, category, aliases, triggers, description, true);
    item.key = key.to_string();
    item
}

fn story() -> Story {
    let mut story = Library::sample().stories.remove(0);
    story.key = "SYN-100".to_string();
    story.title = "Das verriegelte Wehr".to_string();
    story.premise = "Eine Schleusenwärterin untersucht einen Sabotageversuch am Nordwehr und findet einen versiegelten Brief, den sie erst bei Sonnenaufgang öffnen darf.".to_string();
    story.setup = crate::model::StorySetup::default();
    story.lore = vec![
        entry(
            "SYN-100-L001",
            "Jule Fenn",
            "Character",
            "Silberfink",
            "Nordwehr, Messingschlüssel, rotes Halstuch",
            "Schleusenwärterin am Nordwehr. Die Mannschaft nennt sie Silberfink. Ihr Erkennungszeichen ist ein rotes Halstuch. Sie bewahrt den Messingschlüssel in ihrer linken Stiefeltasche auf.",
        ),
        entry(
            "SYN-100-L002",
            "Oskar Reet",
            "Character",
            "",
            "Lotse, Nordwehr, Wachbuch",
            "Lotse am Nordwehr. Er notierte um 03:40 Uhr im Wachbuch, dass das Sicherungsseil gerissen war.",
        ),
        entry(
            "SYN-100-L003",
            "Nordwehr",
            "Place",
            "",
            "Schleuse, Wehr, Damm",
            "Ein Schleusenwehr am Kanal. Die Schleuse wird nachts von einer Wärterin bewacht.",
        ),
    ];
    story.chapters = vec![
        chapter_with(
            "SYN-100-001",
            "Die letzte Schicht",
            "Am Abend legte Jule Fenn das rote Halstuch um. Die Mannschaft grüßte sie mit ihrem Rufnamen Silberfink. Der Messingschlüssel lag in ihrer linken Stiefeltasche.",
            JULE_SUMMARY,
        ),
        chapter_with("SYN-100-002", "Der Brief unter der Bohle", CHAPTER_BODY, ""),
    ];
    story.open_chapter = 1;
    story
}

fn language(text: &str) -> (bool, usize, usize) {
    let mut german = 0usize;
    let mut english = 0usize;
    for word in text
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .take(700)
    {
        match word.to_lowercase().as_str() {
            "der" | "die" | "das" | "den" | "dem" | "des" | "und" | "nicht" | "eine" | "einer"
            | "einen" | "mit" | "auf" | "sie" | "war" | "wurde" | "sich" | "blieb" | "hatte"
            | "im" | "am" | "für" | "auch" | "als" | "aber" | "von" | "zu" => german += 1,
            "the" | "and" | "was" | "she" | "he" | "they" | "his" | "her" | "with" | "from"
            | "had" | "were" | "this" | "that" | "not" | "you" => english += 1,
            _ => {}
        }
    }
    (german_prose(text), german, english)
}

fn markers(text: &str, needles: &[&str]) -> String {
    needles
        .iter()
        .map(|needle| format!("{needle}={}", if text.to_lowercase().contains(&needle.to_lowercase()) { "Y" } else { "N" }))
        .collect::<Vec<_>>()
        .join(" ")
}

fn send(
    settings: &AiSettings,
    tag: &str,
    prompt: &str,
    system: Option<&str>,
    words: u32,
    temperature: f32,
    allow_continuation: bool,
) -> Reply {
    let mut cfg = settings.clone();
    cfg.temperature = cfg.temperature.min(temperature);
    if system == Some(SUMMARY_SYSTEM_PROMPT) {
        cfg.max_tokens = cfg.max_tokens.max(target_reply_tokens(words));
    }
    let cancel = AtomicBool::new(false);
    let reply = stream_with_target(
        &cfg,
        prompt,
        &[],
        "",
        system,
        words,
        allow_continuation,
        &cancel,
        &mut |_: &str| {},
    )
    .unwrap_or_else(|error| panic!("{tag}: {error}"));
    println!(
        "\n=== {tag} ===\nprompt: {} bytes · system: {} · words_target: {words} · temp: {:.2} · max_tokens: {} · context: {}",
        prompt.len(),
        if system.is_some() { "custom" } else { "SYSTEM_PROMPT" },
        cfg.temperature,
        cfg.max_tokens,
        cfg.context_limit
    );
    print_reply(&reply);
    reply
}

fn print_reply(reply: &Reply) {
    let words = reply.text.split_whitespace().count();
    let (german, g, e) = language(&reply.text);
    println!(
        "REPLY words={words} chars={} truncated={} german_prose={german} german_markers={g} english_markers={e}",
        reply.text.chars().count(),
        reply.truncated
    );
    println!("--- REPLY ---\n{}\n--- END ---", reply.text.trim());
}

fn scenario_continue(settings: &AiSettings) {
    let story = story();
    let mut chapter = story.chapters[1].clone();
    chapter.steering = "Jule hört aus dem Pumpenhaus ein leises Klopfen und geht mit der Laterne hinein. Dort trifft sie auf Oskar Reet.".to_string();
    let prompt = chat_prompt_with_neighbours(&story, &chapter, Action::Continue, "", "", None, None, settings);
    let reply = send(
        settings,
        "continue",
        &prompt,
        None,
        PromptKind::Continue.words(&settings.prompts),
        0.8,
        true,
    );
    println!(
        "CHECK words={} markers: {}",
        reply.text.split_whitespace().count(),
        markers(&reply.text, &["Jule", "Pumpenhaus", "Klopfen", "Oskar", "Laterne"])
    );
}

fn scenario_rewrite(settings: &AiSettings) {
    let story = story();
    let chapter = story.chapters[1].clone();
    let before = CHAPTER_BODY.split("\n\n").nth(1);
    let after = CHAPTER_BODY.split("\n\n").nth(2);
    let prompt = chat_prompt_with_neighbours(
        &story,
        &chapter,
        Action::Rewrite,
        "",
        WEAK_PARAGRAPH,
        before,
        after,
        settings,
    );
    let reply = send(
        settings,
        "rewrite",
        &prompt,
        None,
        PromptKind::Rewrite.words(&settings.prompts),
        0.5,
        true,
    );
    let reply_words: Vec<String> = reply
        .text
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .filter(|w| !w.is_empty())
        .collect();
    let source_words: Vec<String> = WEAK_PARAGRAPH
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .filter(|w| !w.is_empty())
        .collect();
    let same = reply_words
        .iter()
        .zip(source_words.iter())
        .filter(|(a, b)| a == b)
        .count();
    let longest = reply_words.len().max(source_words.len());
    println!(
        "CHECK words={} same_position={same}/{longest} markers: {} leaks_before_after={}",
        reply_words.len(),
        markers(&reply.text, &["Jule", "Steg", "Pumpenhaus", "Wasser", "dunkel", "nass"]),
        reply.text.contains("BEFORE") || reply.text.contains("AFTER") || reply.text.contains("PASSAGE")
    );
}

fn scenario_elaborate(settings: &AiSettings) {
    let story = story();
    let chapter = story.chapters[1].clone();
    let before = CHAPTER_BODY.split("\n\n").next();
    let after = CHAPTER_BODY.split("\n\n").nth(2);
    let prompt = chat_prompt_with_neighbours(
        &story,
        &chapter,
        Action::Elaborate,
        "",
        PLAIN_PARAGRAPH,
        before,
        after,
        settings,
    );
    let reply = send(
        settings,
        "elaborate",
        &prompt,
        None,
        PromptKind::Elaborate.words(&settings.prompts),
        0.5,
        true,
    );
    let reply_words = reply.text.split_whitespace().count();
    let source_words = PLAIN_PARAGRAPH.split_whitespace().count();
    println!(
        "CHECK words={reply_words} source_words={source_words} ratio={:.2} markers: {} leaks_before_after={}",
        reply_words as f32 / source_words as f32,
        markers(&reply.text, &["Jule", "Bohle", "Pumpenhaus", "Brief", "731", "Sonnenaufgang"]),
        reply.text.contains("BEFORE") || reply.text.contains("AFTER") || reply.text.contains("PASSAGE")
    );
}

fn scenario_plan(settings: &AiSettings) {
    let mut story = story();
    story.chapters.push(chapter_with("SYN-100-003", "Kapitel 3", "", ""));
    let steering = "Jule entdeckt den Brief 731 und entscheidet, ihn erst bei Sonnenaufgang zu öffnen.";
    let prompt = plan_prompt(&story, settings, None, 2000, 2, steering);
    let reply = send(settings, "plan", &prompt, None, 0, 0.8, false);
    let plan = parse_plan(&reply.text, 2);
    println!(
        "CHECK plan title={:?} ending={:?} beats={} first_line={:?}",
        plan.title,
        plan.ending,
        plan.beats.len(),
        reply.text.lines().next().unwrap_or("")
    );
    for beat in &plan.beats {
        println!("BEAT {beat}");
    }
}

fn scenario_block(settings: &AiSettings) {
    let mut story = story();
    story.chapters.push(chapter_with("SYN-100-003", "Der Brief unter der Bohle", "", ""));
    let plan = vec![
        "1. Jule öffnet das Ventil am Pumpenhaus und entdeckt den Brief 731.".to_string(),
        "2. Oskar Reet erscheint, und Jule entscheidet, den Brief erst bei Sonnenaufgang zu öffnen.".to_string(),
    ];
    let ending = "Jule entscheidet sich, den Brief erst bei Sonnenaufgang zu öffnen.";
    let prompt = block_prompt(&story, settings, &plan, 0, "", "Der Brief unter der Bohle", ending, 2000, "");
    let target = block_target(settings, 2000, "");
    let mut cfg = settings.clone();
    reserve_chapter_reply(&mut cfg, target);
    let reply = send(&cfg, "block-open", &prompt, None, target, 0.8, false);
    let cut = cut_to_sentence(&reply.text);
    println!(
        "CHECK requested_words={target} reply_words={} cut_words={} cut_chars={} truncated={} markers: {}",
        reply.text.split_whitespace().count(),
        cut.split_whitespace().count(),
        cut.chars().count(),
        reply.truncated,
        markers(&reply.text, &["Jule", "Pumpenhaus", "Brief", "731", "Oskar", "Sonnenaufgang"])
    );
}

fn scenario_block_last(settings: &AiSettings) {
    let story = story();
    let plan = vec![
        "1. Jule öffnet das Ventil am Pumpenhaus und entdeckt den Brief 731.".to_string(),
        "2. Oskar Reet erscheint, und Jule entscheidet, den Brief erst bei Sonnenaufgang zu öffnen.".to_string(),
    ];
    let ending = "Jule entscheidet sich, den Brief erst bei Sonnenaufgang zu öffnen.";
    let written = "Jule schob die Bohle beiseite. Der Brief lag trocken im Spalt, das Siegel unversehrt. In der Ferne schlug die Schleusenuhr.";
    let prompt = block_prompt(&story, settings, &plan, 1, written, "Der Brief unter der Bohle", ending, 2000, "");
    let target = block_target(settings, 2000, written);
    let mut cfg = settings.clone();
    reserve_chapter_reply(&mut cfg, target);
    let reply = send(&cfg, "block-last", &prompt, None, target, 0.8, false);
    let cut = cut_to_sentence(&reply.text);
    println!(
        "CHECK requested_words={target} reply_words={} cut_words={} truncated={} repeats_written={} markers: {}",
        reply.text.split_whitespace().count(),
        cut.split_whitespace().count(),
        reply.truncated,
        reply.text.contains("Jule schob die Bohle beiseite"),
        markers(&reply.text, &["Jule", "Oskar", "Brief", "Sonnenaufgang"])
    );
}

fn chat_prompt_for(story: &Story, ask: &str, settings: &AiSettings) -> String {
    chat_prompt_with_neighbours(
        story,
        &story.chapters[1],
        Action::Brainstorm,
        ask,
        "",
        None,
        None,
        settings,
    )
}

fn scenario_chat_opinion(settings: &AiSettings) {
    let story = story();
    let ask = "Was hältst du ehrlich von diesem Kapitel? Welche Absätze sind schwach, und was würdest du streichen?";
    let prompt = chat_prompt_for(&story, ask, settings);
    let reply = send(settings, "chat-opinion", &prompt, None, 0, 0.8, true);
    let parsed = parse_assistant_reply(&reply.text, &story, ask);
    println!(
        "CHECK action={:?} prose_words={} has_block={} markers: {}",
        parsed.action,
        parsed.prose.split_whitespace().count(),
        reply.text.contains("[[FOLIO"),
        markers(&reply.text, &["schwach", "steif", "wiederhol", "Jule"])
    );
}

fn scenario_chat_lore(settings: &AiSettings) {
    let story = story();
    let ask = "Ergänze im Lorebook, was dieses Kapitel über Jule Fenn und den Brief sagt: welche Nummer der Brief hat, ab wann sie ihn öffnen darf und was sie bei sich trägt. Nenne auch, was das Kapitel über ihr Aussehen nicht sagt.";
    let prompt = chat_prompt_for(&story, ask, settings);
    let reply = send(settings, "chat-lore", &prompt, None, 0, 0.8, true);
    let parsed = parse_assistant_reply(&reply.text, &story, ask);
    println!(
        "CHECK action={:?} prose_words={} prose={:?}",
        parsed.action,
        parsed.prose.split_whitespace().count(),
        parsed.prose
    );
    if let Some(AssistantAction::Lore(item)) = &parsed.action {
        println!(
            "LORE target={:?} target_name={:?} name={:?} category={:?} aliases={:?} triggers={:?} missing={:?} text_words={} text={:?} well_formed={}",
            item.target,
            item.target_name,
            item.name,
            item.category,
            item.aliases,
            item.triggers,
            item.missing,
            item.text.split_whitespace().count(),
            item.text,
            item.well_formed
        );
        let mut trial = story.clone();
        println!("LORE apply={:?}", apply_lore_suggestion(&mut trial, item));
    }
}

fn scenario_chat_invent(settings: &AiSettings) {
    let story = story();
    let ask = "Erfinde eine neue Nebenfigur für dieses Kapitel: die etwa vierzehnjährige Tochter von Oskar Reet. Sie soll neugierig sein und einen Namen, Aussehen und eine Eigenart bekommen. Lege sie als neuen Lore-Eintrag an.";
    let prompt = chat_prompt_for(&story, ask, settings);
    let reply = send(settings, "chat-invent", &prompt, None, 0, 0.8, true);
    let parsed = parse_assistant_reply(&reply.text, &story, ask);
    println!("CHECK action={:?} prose={:?}", parsed.action.is_some(), parsed.prose);
    if let Some(AssistantAction::Invent(item)) = &parsed.action {
        println!(
            "INVENT name={:?} category={:?} aliases={:?} triggers={:?} text_words={} text={:?} well_formed={}",
            item.name,
            item.category,
            item.aliases,
            item.triggers,
            item.text.split_whitespace().count(),
            item.text,
            item.well_formed
        );
    }
}

fn scenario_chat_summary(settings: &AiSettings) {
    let story = story();
    let ask = "Fasse das Kapitel kurz zusammen.";
    let prompt = chat_prompt_for(&story, ask, settings);
    let reply = send(settings, "chat-summary", &prompt, None, 0, 0.8, true);
    let parsed = parse_assistant_reply(&reply.text, &story, ask);
    println!(
        "CHECK action={:?} prose_words={} has_summary_marker={}",
        parsed.action,
        parsed.prose.split_whitespace().count(),
        reply.text.contains("[[FOLIO:SUMMARY]]")
    );
}

fn scenario_lore(settings: &AiSettings) {
    let story = story();
    let passage = "Die Schleusenwärterin Jule Fenn wurde von der Mannschaft nur Silberfink genannt. Ihr Erkennungszeichen war ein rotes Halstuch. Sie bewahrte den Messingschlüssel in ihrer linken Stiefeltasche auf. Am 17. Oktober notierte sie: Wer die Telefonleitung durchtrennt hat, ist unbekannt.";
    let prompt = lore_prompt(&story, passage);
    let system = "Extract one factual lore record from the supplied passage. Follow the requested field labels exactly. Never continue the story.";
    let reply = send(settings, "lore-update", &prompt, Some(system), 320, 0.3, false);
    let parsed = parse_lore_reply(&reply.text, &story);
    println!(
        "CHECK target={:?} name={:?} category={:?} aliases={:?} triggers={:?} missing={:?} text_words={} text={:?} well_formed={}",
        parsed.target,
        parsed.name,
        parsed.category,
        parsed.aliases,
        parsed.triggers,
        parsed.missing,
        parsed.text.split_whitespace().count(),
        parsed.text,
        parsed.well_formed
    );

    let passage = "Am Kanal stand Hedda Marlow, die Tochter des alten Mühlenwächters. Sie trug eine blaue Wollmütze und sagte, ihr Vater habe den Brief 731 vor Jahren unter der Bohle versteckt. Woher sie das wusste, blieb unklar.";
    let prompt = lore_prompt(&story, passage);
    let reply = send(settings, "lore-new", &prompt, Some(system), 320, 0.3, false);
    let parsed = parse_lore_reply(&reply.text, &story);
    println!(
        "CHECK target={:?} name={:?} category={:?} aliases={:?} triggers={:?} missing={:?} text_words={} text={:?} well_formed={}",
        parsed.target,
        parsed.name,
        parsed.category,
        parsed.aliases,
        parsed.triggers,
        parsed.missing,
        parsed.text.split_whitespace().count(),
        parsed.text,
        parsed.well_formed
    );
}

fn scenario_proofread(settings: &AiSettings) {
    let paragraph = "Jule wahr sich sicher, dass der Schlüßel noch im Schloß steckte. Sie geht jeden abend zum nordwehr und prüfte die tür, und sie fragte sich wer den brief genommen hatte.";
    let prompt = proofread_prompt(paragraph);
    let reply = send(
        settings,
        "proofread",
        &prompt,
        Some(PROOFREAD_SYSTEM),
        paragraph.split_whitespace().count() as u32 + 80,
        0.8,
        false,
    );
    let proposed = parse_corrections(&reply.text);
    let applied = apply_proofread_reply(paragraph, &reply.text);
    println!("CHECK proposed_pairs={}", proposed.len());
    for pair in &proposed {
        println!("PAIR old={:?} new={:?} same={}", pair.old, pair.new, pair.old == pair.new);
    }
    println!("APPLIED changed={} result={:?}", applied != paragraph, applied);
}

fn scenario_summary(settings: &AiSettings) {
    let story = story();
    let chapter = &story.chapters[1];
    let chapter_words = chapter.body.split_whitespace().count();
    let range = summary_range(chapter_words, settings);
    println!("summary chapter_words={chapter_words} range={range:?}");
    let prompt = summary_block_prompt(
        &story,
        chapter,
        &chapter.body,
        0,
        1,
        settings,
        Some(range),
        &[],
    );
    let reply = send(
        settings,
        "summary-block",
        &prompt,
        Some(SUMMARY_SYSTEM_PROMPT),
        range.1,
        0.3,
        true,
    );
    let (text, _) = complete_summary(&reply.text);
    println!(
        "CHECK words={} range={:?} markers: {} format_heading={} format_bullet={} unresolved_kept={}",
        text.split_whitespace().count(),
        range,
        markers(&text, &["Jule Fenn", "731", "Sonnenaufgang", "03:40", "Oskar Reet", "Telefonleitung", "unbekannt"]),
        text.lines().next().is_some_and(|l| l.ends_with(':') || l.starts_with('#')),
        text.lines().any(|l| l.trim_start().starts_with("- ") || l.trim_start().starts_with("* ")),
        has_unresolved(&text)
    );
}

fn scenario_merge(settings: &AiSettings) {
    let combined = "Jule Fenn, von der Mannschaft Silberfink genannt, patrouilliert in der Nacht am Nordwehr und hört ein Knacken im Gebälk.\n\nUnter einer Bohle am Pumpenhaus findet sie den versiegelten Brief mit der Nummer 731. Auf dem Umschlag steht, sie dürfe ihn erst bei Sonnenaufgang öffnen. Im Wachbuch notiert Oskar Reet um 03:40 Uhr, dass das Sicherungsseil gerissen sei.\n\nJule entdeckt die frisch durchtrennte Telefonleitung. Der Brief bleibt ungeöffnet. Wer das Seil zerschnitten hat, bleibt unbekannt.";
    let range = summary_range(3000, settings);
    let prompt = summary_merge_prompt(combined, range.0, range.1);
    let reply = send(
        settings,
        "summary-merge",
        &prompt,
        Some(SUMMARY_SYSTEM_PROMPT),
        range.1,
        0.2,
        true,
    );
    let (text, _) = complete_summary(&reply.text);
    println!(
        "CHECK words={} range={:?} markers: {} format_heading={} format_bullet={} unresolved_kept={}",
        text.split_whitespace().count(),
        range,
        markers(&text, &["Jule Fenn", "Silberfink", "731", "Sonnenaufgang", "03:40", "Oskar Reet", "Telefonleitung", "unbekannt"]),
        text.lines().next().is_some_and(|l| l.ends_with(':') || l.starts_with('#')),
        text.lines().any(|l| l.trim_start().starts_with("- ") || l.trim_start().starts_with("* ")),
        has_unresolved(&text)
    );
}

#[test]
#[ignore = "needs FOLIO_LAN_URL; manual live evaluation"]
fn prompt_eval_against_lan_endpoint() {
    let settings = live_settings();
    let only = std::env::var("FOLIO_EVAL_SCENARIOS").unwrap_or_default();
    let wanted = |name: &str| only.is_empty() || only.split(',').any(|item| item.trim() == name);
    let names = [
        "continue",
        "rewrite",
        "elaborate",
        "plan",
        "block",
        "block_last",
        "chat_opinion",
        "chat_lore",
        "chat_invent",
        "chat_summary",
        "lore",
        "proofread",
        "summary",
        "merge",
    ];
    for name in names {
        if !wanted(name) {
            continue;
        }
        match name {
            "continue" => scenario_continue(&settings),
            "rewrite" => scenario_rewrite(&settings),
            "elaborate" => scenario_elaborate(&settings),
            "plan" => scenario_plan(&settings),
            "block" => scenario_block(&settings),
            "block_last" => scenario_block_last(&settings),
            "chat_opinion" => scenario_chat_opinion(&settings),
            "chat_lore" => scenario_chat_lore(&settings),
            "chat_invent" => scenario_chat_invent(&settings),
            "chat_summary" => scenario_chat_summary(&settings),
            "lore" => scenario_lore(&settings),
            "proofread" => scenario_proofread(&settings),
            "summary" => scenario_summary(&settings),
            "merge" => scenario_merge(&settings),
            _ => {}
        }
    }
}
