//! Block splitting and the block/merge prompts.

use super::*;

fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

fn all_words<'a>(body: &'a str, blocks: &[std::ops::Range<usize>]) -> Vec<&'a str> {
    blocks
        .iter()
        .flat_map(|range| body[range.clone()].split_whitespace())
        .collect()
}

#[test]
fn a_short_chapter_is_one_block() {
    let body = "Mira opened the door.\n\nOutside, the sea was quiet.";
    let blocks = summary_blocks(body, SUMMARY_BLOCK_WORDS);
    assert_eq!(blocks.len(), 1);
    assert_eq!(&body[blocks[0].clone()], body);
}

#[test]
fn blank_text_has_no_blocks() {
    assert!(summary_blocks("", SUMMARY_BLOCK_WORDS).is_empty());
    assert!(summary_blocks(" \n\n \t ", SUMMARY_BLOCK_WORDS).is_empty());
}

#[test]
fn blocks_fill_to_the_limit_and_keep_every_word() {
    // One-word sentences, so every boundary is also a sentence end.
    let paragraph = "word. ".repeat(500);
    let body = format!("{paragraph}\n\n{paragraph}\n\n{paragraph}");
    let blocks = summary_blocks(&body, 1200);
    assert_eq!(blocks.len(), 2, "1500 words need two blocks");
    for range in &blocks {
        let text = body[range.clone()].trim_end();
        assert!(words(text) <= 1200);
        assert!(text.ends_with('.'), "block ended mid-sentence: {text:?}");
    }
    assert_eq!(
        all_words(&body, &blocks),
        body.split_whitespace().collect::<Vec<_>>(),
        "no word may be lost or repeated"
    );
}

#[test]
fn a_giant_paragraph_is_split_at_sentences_and_stays_bounded() {
    let body = (0..3000)
        .map(|index| format!("Sentence {index}."))
        .collect::<Vec<_>>()
        .join(" ");
    let blocks = summary_blocks(&body, 1200);
    assert!(blocks.len() >= 3, "blocks were {blocks:?}");
    for range in &blocks {
        assert!(
            words(&body[range.clone()]) <= SUMMARY_BLOCK_MAX_WORDS,
            "block {} is too large",
            words(&body[range.clone()])
        );
    }
    assert_eq!(
        all_words(&body, &blocks),
        body.split_whitespace().collect::<Vec<_>>()
    );
}

#[test]
fn the_block_size_is_a_setting_and_blocks_end_at_sentences() {
    let mut settings = AiSettings::default();
    assert_eq!(summary_block_size(&settings), SUMMARY_BLOCK_WORDS);

    settings.summary_block_size = 1000;
    assert_eq!(summary_block_size(&settings), 1000);
    let body = (0..2500)
        .map(|index| format!("Sentence {index}."))
        .collect::<Vec<_>>()
        .join(" ");
    let blocks = summary_blocks(&body, summary_block_size(&settings));
    assert!(blocks.len() >= 3, "blocks were {blocks:?}");
    for range in &blocks {
        let text = body[range.clone()].trim_end();
        assert!(
            text.ends_with('.'),
            "a block ended in the middle of a sentence: {text:?}"
        );
        assert!(
            words(text) <= 1000,
            "block is over the limit: {}",
            words(text)
        );
    }
    assert_eq!(
        all_words(&body, &blocks),
        body.split_whitespace().collect::<Vec<_>>()
    );

    // A hand-edited file cannot ask for a useless block size.
    settings.summary_block_size = 1;
    assert_eq!(summary_block_size(&settings), SUMMARY_BLOCK_MIN_WORDS);
    settings.summary_block_size = 99_999;
    assert_eq!(summary_block_size(&settings), SUMMARY_BLOCK_MAX_WORDS);
}

#[test]
fn a_sentence_longer_than_the_limit_is_not_cut() {
    // One 1,201-word sentence, then two short ones. The limit is 1000, but the
    // long sentence must stay whole.
    let body = format!("{}end. Short one. Next sentence.", "word ".repeat(1200));
    let blocks = summary_blocks(&body, 1000);
    assert_eq!(blocks.len(), 2, "blocks were {blocks:?}");
    let first = body[blocks[0].clone()].trim_end();
    assert!(
        first.ends_with("end."),
        "cut inside the sentence: {first:?}"
    );
    assert_eq!(words(first), 1201);
    assert_eq!(
        body[blocks[1].clone()].trim_end(),
        "Short one. Next sentence."
    );
}

#[test]
fn umlauts_and_emoji_never_split_a_character() {
    let body = "Über den Hafen. 🌊 ".repeat(1400);
    let blocks = summary_blocks(&body, 1200);
    assert!(!blocks.is_empty());
    for range in &blocks {
        assert!(
            body.get(range.clone()).is_some(),
            "range {range:?} is not a byte boundary"
        );
        assert!(words(&body[range.clone()]) <= SUMMARY_BLOCK_MAX_WORDS);
    }
    assert_eq!(
        all_words(&body, &blocks),
        body.split_whitespace().collect::<Vec<_>>()
    );
}

#[test]
fn a_block_prompt_says_which_part_it_is_and_to_cover_all_of_it() {
    let library = Library::sample();
    let story = &library.stories[0];
    let chapter = &story.chapters[0];
    let settings = AiSettings::default();
    let prompt = summary_block_prompt(story, chapter, "Later passage.", 1, 5, &settings, None, &[]);
    assert!(prompt.contains("part 2 of 5"), "{prompt}");
    assert!(prompt.contains("including its last sentence"), "{prompt}");
    assert!(prompt.contains("No imagery"), "{prompt}");
    assert!(prompt.contains("matter-of-fact"), "{prompt}");
}

#[test]
fn the_merge_prompt_asks_for_every_event_and_no_imagery() {
    let prompt = summary_merge_prompt("Mira opens the door. Wren waits.", 150, 300);
    assert!(
        prompt.contains("Keep every event from every block"),
        "{prompt}"
    );
    assert!(prompt.contains("never drop an event"), "{prompt}");
    assert!(prompt.contains("no imagery"), "{prompt}");
}

#[test]
fn a_six_thousand_word_chapter_is_five_blocks_and_keeps_every_word() {
    // 6,000 one-word sentences, the size the author tested.
    let body = (0..6000)
        .map(|index| format!("word{index}."))
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(body.split_whitespace().count(), 6000);
    let blocks = summary_blocks(&body, 1200);
    assert_eq!(blocks.len(), 5, "blocks were {blocks:?}");
    assert_eq!(
        all_words(&body, &blocks),
        body.split_whitespace().collect::<Vec<_>>(),
        "every word of a long chapter must reach a block"
    );
    for range in &blocks {
        assert!(
            words(&body[range.clone()]) <= SUMMARY_BLOCK_MAX_WORDS,
            "a block grew past the maximum"
        );
    }
}

#[test]
fn the_word_target_is_the_target_of_each_block() {
    let mut settings = AiSettings::default();
    assert_eq!(summary_block_words(&settings), 200);

    settings.prompts.summary.words = Some(140);
    assert_eq!(summary_block_words(&settings), 140);

    settings.prompts.summary.words = Some(0);
    assert_eq!(
        summary_block_words(&settings),
        0,
        "no target means no target"
    );
}

#[test]
fn later_blocks_see_earlier_names_but_not_the_earlier_passage() {
    let library = Library::sample();
    let story = &library.stories[0];
    let chapter = &story.chapters[2];
    let settings = AiSettings {
        summary_window: 0,
        ..Default::default()
    };

    let first = summary_block_prompt(story, chapter, "First passage.", 0, 3, &settings, None, &[]);
    assert!(first.contains("STORY SO FAR"), "{first}");
    assert!(first.contains("PASSAGE:\nFirst passage."), "{first}");
    assert!(first.contains("Summarize the passage below"), "{first}");

    let earlier =
        vec!["Mira Vale returns to Brinehouse; the woman with the map is Mira.".to_string()];
    let later = summary_block_prompt(
        story,
        chapter,
        "Second passage.",
        1,
        3,
        &settings,
        None,
        &earlier,
    );
    assert!(later.contains("PASSAGE:\nSecond passage."), "{later}");
    assert!(later.contains("EARLIER IN THIS CHAPTER"), "{later}");
    assert!(later.contains("Mira Vale"), "{later}");
    assert!(
        !later.contains("First passage."),
        "a block must not see another block's raw text: {later}"
    );
    assert!(
        !later.contains("STORY SO FAR"),
        "the prior chapters must not be repeated for every block"
    );
    assert!(later.contains("never call a named person"), "{later}");
}

#[test]
fn earlier_summaries_keep_the_intro_and_the_recent_blocks() {
    let parts: Vec<String> = (0..400)
        .map(|index| format!("Block {index} names Mira Vale."))
        .collect();
    let text = earlier_summaries_context(&parts, 6000).expect("context");
    assert!(text.contains("Block 0 "), "the intro must survive");
    assert!(text.contains("Block 399 "), "the latest must survive");
    assert!(
        !text.contains("Block 10 "),
        "the middle is dropped once the budget is tight"
    );
}

#[test]
fn a_block_prompt_does_not_cut_the_passage_at_a_character_limit() {
    let library = Library::sample();
    let story = &library.stories[0];
    let chapter = &story.chapters[0];
    let settings = AiSettings::default();
    let passage = "word ".repeat(5000);
    let prompt = summary_block_prompt(story, chapter, &passage, 0, 2, &settings, None, &[]);
    assert!(
        prompt.contains(passage.trim()),
        "the whole block must reach the model"
    );
}

#[test]
fn the_merge_prompt_keeps_the_whole_combined_summary() {
    let combined = "A fact that must survive. ".repeat(1000);
    let prompt = summary_merge_prompt(&combined, 150, 300);
    assert!(
        prompt.contains(combined.trim()),
        "the merge must see every part"
    );
}

#[test]
fn the_merge_prompt_asks_for_one_continuous_text() {
    let combined = "Mira opens the door. The boy gives her a key.";
    let prompt = summary_merge_prompt(combined, 150, 180);
    assert!(prompt.contains("one continuous past-tense, third-person summary"));
    assert!(prompt.contains("Remove repetition and seams"));
    assert!(prompt.contains("COMBINED BLOCK SUMMARIES:\nMira opens the door."));
    assert!(
        prompt.contains("at least 150 and at most 180 words"),
        "the whole-chapter range belongs to the merge: {prompt}"
    );
    assert!(prompt.contains("do not add themes"), "{prompt}");

    // When the floor and ceiling meet, there is one count rather than a range.
    let fixed = summary_merge_prompt(combined, 150, 150);
    assert!(fixed.contains("about 150 words"), "{fixed}");
}

#[test]
fn a_runaway_summary_is_trimmed_at_a_sentence_end() {
    // Five sentences of ten words each: 50 words against a 20-word target
    // (limit 24) keeps the first two sentences.
    let sentence = "One two three four five six seven eight nine ten. ";
    let text = sentence.repeat(5);
    let (trimmed, changed) = trim_to_target(&text, 20);
    assert!(changed);
    assert_eq!(trimmed, sentence.repeat(2).trim_end());
    assert_eq!(trimmed.split_whitespace().count(), 20);
    assert!(trimmed.ends_with('.'));
}

#[test]
fn a_summary_within_the_tolerance_is_left_alone() {
    let text = "One two three. Four five six.";
    // 6 words against a target of 6: well inside 20%.
    assert_eq!(trim_to_target(text, 6), (text.to_string(), false));
    // The tolerance is +20%: 12 words against 10 (limit 12) still fit.
    let twelve = "one two three four five six seven eight nine ten eleven twelve";
    assert_eq!(trim_to_target(twelve, 10), (twelve.to_string(), false));
    // A target of zero means no limit.
    let long = "word. ".repeat(500);
    assert!(!trim_to_target(&long, 0).1);
}

#[test]
fn trimming_never_cuts_a_sentence_even_when_it_is_too_long() {
    let first = "This single sentence is deliberately much longer than the target and still must survive whole";
    let text = format!("{first}. A second sentence follows here.");
    let (trimmed, changed) = trim_to_target(&text, 5);
    assert!(changed);
    assert_eq!(trimmed, format!("{first}."));
    assert!(trimmed.ends_with('.'), "a full sentence survives");
}

#[test]
fn trimming_is_unicode_safe() {
    let text = "Mira trug einen Mantel — schwer und nass. Dann ging sie hinaus. Der Regen blieb.";
    let (trimmed, changed) = trim_to_target(text, 6);
    assert!(changed);
    assert!(text.starts_with(&trimmed));
    assert!(trimmed.ends_with('.'));
}

#[test]
fn the_merge_range_scales_with_the_chapter_and_has_safe_bounds() {
    let mut settings = AiSettings::default();
    assert_eq!(summary_min_words(&settings), DEFAULT_SUMMARY_MIN_WORDS);
    assert_eq!(DEFAULT_SUMMARY_MIN_WORDS, 150);
    assert_eq!(summary_max_percent(&settings), DEFAULT_SUMMARY_MAX_PERCENT);
    assert_eq!(DEFAULT_SUMMARY_MAX_PERCENT, 10);

    // 10 % of 6,000 words is 600; a short chapter keeps the 150-word floor.
    assert_eq!(summary_range(6_000, &settings), (150, 600));
    assert_eq!(summary_range(1_000, &settings), (150, 150));
    assert_eq!(summary_range(10_000, &settings), (150, 1000));
    assert_eq!(summary_range(6_001, &settings), (150, 601), "round up");

    settings.prompts.summary_min_words = Some(50);
    assert_eq!(summary_min_words(&settings), 100, "lowest floor is 100");
    settings.prompts.summary_min_words = Some(5_000);
    assert_eq!(
        summary_min_words(&settings),
        1_000,
        "highest floor is 1,000"
    );
    settings.prompts.summary_max_percent = Some(0);
    assert_eq!(summary_max_percent(&settings), 1, "lowest share is 1 %");
    settings.prompts.summary_max_percent = Some(50);
    assert_eq!(summary_max_percent(&settings), 20, "highest share is 20 %");

    // The two length settings are independent of the per-block target.
    settings.prompts.summary.words = Some(70);
    assert_eq!(summary_block_words(&settings), 70);
    assert_eq!(summary_range(6_000, &settings), (1_000, 1_200));
}

#[test]
fn a_single_block_uses_the_whole_chapter_range() {
    let library = Library::sample();
    let story = &library.stories[0];
    let chapter = &story.chapters[0];
    let settings = AiSettings::default();
    let prompt = summary_block_prompt(
        story,
        chapter,
        "Only passage.",
        0,
        1,
        &settings,
        Some((150, 300)),
        &[],
    );
    assert!(
        prompt.contains("at least 150 and at most 300 words"),
        "{prompt}"
    );
    assert!(!prompt.contains("at most 200 words"), "{prompt}");
}

#[test]
fn extreme_spans_preserve_the_source_and_respect_utf8() {
    let body = "Tür ".repeat(6001);
    let blocks = summary_blocks(&body, 1000);
    assert_eq!(
        all_words(&body, &blocks),
        body.split_whitespace().collect::<Vec<_>>()
    );
    assert!(blocks.iter().all(|r| words(&body[r.clone()]) <= 1000));
    let huge = "漢字🦊".repeat(9000);
    let ranges = summary_blocks(&huge, 1000);
    assert!(ranges.iter().all(|r| !r.is_empty() && r.len() <= 24000));
    assert_eq!(
        ranges.iter().map(|r| &huge[r.clone()]).collect::<String>(),
        huge
    );
    let quoted = "„Ende.“ ".repeat(1500);
    assert_eq!(summary_blocks(&quoted, 1000).len(), 2);
}

#[test]
fn local_windows_keep_endings_and_exclude_future_chapters() {
    let mut library = Library::sample();
    let story = &mut library.stories[0];
    story.chapters[0].summary = format!("Mira {}OLD_END.", "Wald ".repeat(600));
    story.chapters[1].summary = format!("Tara {}RECENT_END.", "Tür ".repeat(600));
    story.chapters[2].summary = "FUTURE_SECRET".into();
    for limit in [32768, 131072] {
        let context = prior_context(story, 2, 1, limit);
        assert!(context.contains("OLD_END.") && context.contains("RECENT_END."));
        assert!(!context.contains("FUTURE_SECRET"));
        let settings = AiSettings {
            context_limit: limit,
            ..Default::default()
        };
        let parts = vec!["Mira fand den Schlüssel. ".repeat(45); 20];
        let prompt = summary_block_prompt(
            story,
            &story.chapters[2],
            &"Wald. ".repeat(2000),
            20,
            21,
            &settings,
            None,
            &parts,
        );
        assert_eq!(prompt.matches("Mira fand").count(), 900);
        let messages = messages_for(&prompt, &[], "", Some(SUMMARY_SYSTEM_PROMPT));
        assert!(message_room(&settings, &messages).unwrap() >= target_reply_tokens(200) as usize);
    }
}

#[test]
fn language_and_continuity_follow_the_text_and_custom_instructions() {
    let source="Die Pilotin wurde von der Crew Sturmvogel genannt. Sie hielt die Maschine an. Wer den Tank geleert hatte, blieb unbekannt.";
    assert!(german_prose(source));
    assert!(!german_prose(
        "The pilot was known as Raven and she kept the key."
    ));
    let hints = continuity_sentences(source);
    assert!(hints.contains("Sturmvogel") && hints.contains("Tank"));
    assert!(!hints.contains("Maschine"));
    let merge = summary_merge_prompt(source, 150, 180);
    assert!(merge.contains("auf Deutsch"));
    assert_eq!(merge.matches("Sturmvogel").count(), 2);
    assert_eq!(merge.matches("Tank").count(), 2);
    let mut settings = AiSettings::default();
    settings.prompts.summary.text = "Always write in Spanish.".into();
    let library = Library::sample();
    let story = &library.stories[0];
    let prompt = summary_block_prompt(
        story,
        &story.chapters[0],
        source,
        0,
        1,
        &settings,
        None,
        &[],
    );
    assert!(prompt.contains("Always write in Spanish."));
    assert!(!prompt.contains("auf Deutsch"));
}
