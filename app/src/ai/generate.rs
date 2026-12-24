//! Planning a chapter and writing it one block at a time.

use super::*;

/// The model's outline: one line per block, a title when it proposed one, and
/// the ending the chapter must deliver.
pub struct Plan {
    pub title: Option<String>,
    pub ending: Option<String>,
    pub beats: Vec<String>,
}

/// How many replies a word target needs, using the author's own block size.
pub fn block_count(words: u32, settings: &AiSettings) -> usize {
    let size = summary_block_size(settings) as u32;
    (words.div_ceil(size) as usize).clamp(1, 12)
}

/// The words to ask for in this block: the block size, but never more than the
/// chapter still needs. A short reply therefore leaves a larger next request
/// instead of ending the chapter.
pub fn block_target(settings: &AiSettings, words: u32, written: &str) -> u32 {
    let size = summary_block_size(settings) as u32;
    let written = written.split_whitespace().count() as u32;
    words.saturating_sub(written).clamp(120, size)
}

/// The two halves of `prior_context`, kept apart so the budget pass can cut
/// the recent summaries before it touches the older recap.
fn context_blocks(story: &Story, settings: &AiSettings) -> (String, String) {
    // The new chapter already sits at the end; the window must be counted
    // before it, or the empty chapter would push a summary out.
    let position = story.chapters.len().saturating_sub(1);
    (
        story_so_far_block(
            story,
            position,
            settings.recent_window(),
            settings.context_limit,
        )
        .unwrap_or_default(),
        recent_chapters_block(
            story,
            position,
            settings.recent_window(),
            settings.context_limit,
        )
        .unwrap_or_default(),
    )
}

fn story_head(story: &Story) -> String {
    let mut out = story_block(story);
    if let Some(premise) = premise_block(story) {
        out.push_str(&premise);
    }
    out
}

/// Halve one optional block, then drop it. False means there was nothing left.
fn shrink(text: &mut String) -> bool {
    if text.is_empty() {
        return false;
    }
    let chars = text.chars().count();
    *text = if chars <= 80 {
        String::new()
    } else {
        trim_chars(text, chars / 2)
    };
    true
}

/// Join the parts in prompt order. With a reported context window, cut lore
/// first, then recent summaries, then the recap; the plan and the already
/// written tail stay whole because they are what the block must continue from.
fn compose(
    settings: &AiSettings,
    head: &str,
    recap: &str,
    recent: &str,
    lore: &str,
    rest: &str,
) -> String {
    let mut lore = lore.to_string();
    let mut recent = recent.to_string();
    let mut recap = recap.to_string();
    let limit = if settings.context_limit > 0 {
        settings.context_limit * CONTEXT_FILL_PERCENT / 100
    } else {
        0
    };
    loop {
        let prompt = format!("{head}{recap}{recent}{lore}{rest}");
        if limit == 0
            || estimated_tokens(&prompt) <= limit
            || (lore.is_empty() && recent.is_empty() && recap.is_empty())
        {
            return prompt;
        }
        if !shrink(&mut lore) && !shrink(&mut recent) {
            shrink(&mut recap);
        }
    }
}

/// Ask for the beats first; the title is only requested when the author left
/// the field empty.
pub fn plan_prompt(
    story: &Story,
    settings: &AiSettings,
    title_hint: Option<&str>,
    words: u32,
    blocks: usize,
    steering: &str,
) -> String {
    let (recap, recent) = context_blocks(story, settings);
    let title = title_hint.map(str::trim).filter(|title| !title.is_empty());
    let lore_text = format!("{} {}", title.unwrap_or(""), steering);
    let lore = lorebook_for(story, &lore_text).unwrap_or_default();
    // The new chapter is inserted before planning starts.
    let number = story.chapters.len().max(1);

    let mut rest = String::new();
    if let Some(title) = title {
        rest.push_str(&format!("\nCHAPTER TITLE: {title}\n"));
    }
    rest.push_str(&format!(
        "\nTASK: Plan chapter {number} of \"{}\".\nIt should be about {words} words and will be written in {blocks} blocks.\n",
        story.title
    ));
    if title.is_none() {
        rest.push_str("If no chapter title is given, put a fitting title on the first line as\n\"TITLE: <title>\".\n");
    } else {
        rest.push_str("Keep the given chapter title and do not propose another one.\n");
    }
    rest.push_str("Then put a line \"ENDING: <one sentence: what is settled or decided by the end of this chapter>\".\n");
    rest.push_str(&format!(
        "Then return exactly {blocks} numbered lines in total (1 to {blocks}), one beat per\nblock. Do not add extra lines or split a beat across lines. Keep each beat to\none short sentence of at most 25 words: one concrete action or discovery. No\nprose, no other headings, no explanation.\n"
    ));
    if blocks <= 1 {
        rest.push_str("The single beat must carry the whole chapter: open the scene, follow the\ncomplication, and deliver the ending. It must end the chapter on a settled\nline, not on a new turn, a question or a cliffhanger.\n");
    } else {
        rest.push_str("Shape the chapter as a whole: the first beat opens the scene, the beats in\nbetween raise and deepen the conflict, and the last beat delivers the ending.\nOnly the beats before the last end on a turn the next block can continue. The\nlast beat must show the decision or consequence landing and close on a settled\nline, not on a new discovery, a question or a cliffhanger.\n");
    }
    if !steering.trim().is_empty() {
        rest.push_str(&format!("\nSTEERING: {}\n", steering.trim()));
    }
    compose(settings, &story_head(story), &recap, &recent, &lore, &rest)
}

/// One block: the outline, the finished text and the lore their words touch.
#[allow(clippy::too_many_arguments)] // a block needs the whole chapter context
pub fn block_prompt(
    story: &Story,
    settings: &AiSettings,
    plan: &[String],
    block: usize,
    written: &str,
    title: &str,
    ending: &str,
    words: u32,
    steering: &str,
) -> String {
    let (recap, recent) = context_blocks(story, settings);
    let beat = plan.get(block).map(String::as_str).unwrap_or("");
    let opening = written.trim().is_empty();
    let written_tail = tail(written.trim(), 1200);
    let lore_text = format!("{} {} {} {}", title, beat, steering, written_tail);
    let lore = lorebook_for(story, &lore_text).unwrap_or_default();

    let mut rest = String::new();
    if !title.trim().is_empty() {
        rest.push_str(&format!("\nCHAPTER TITLE: {}\n", title.trim()));
    }
    if !ending.trim().is_empty() {
        rest.push_str(&format!("\nCHAPTER ENDING: {}\n", ending.trim()));
    }
    rest.push_str("\nCHAPTER PLAN\n");
    for (index, item) in plan.iter().enumerate() {
        rest.push_str(&format!("{}. {}\n", index + 1, strip_marker(item)));
    }
    let shown_tail = if opening {
        "(nothing yet — this is the opening block)"
    } else {
        &written_tail
    };
    rest.push_str(&format!(
        "\nALREADY WRITTEN (last ~1,200 characters):\n{shown_tail}\n"
    ));
    let last = block + 1 >= plan.len().max(1);
    let task = if last && opening {
        "Write the whole chapter: open the scene, follow the plan and deliver the\nchapter ending above on a settled line. Nothing new begins after it. Stop before\nthe next action starts: the last sentence states a completed outcome or\ndecision."
    } else if last {
        "This is the closing block. Nothing new begins: show the consequence landing\nand end on a finished line. Do not end on an action in progress, a new\nquestion or a cliffhanger. Stop before the next action starts: the last\nsentence states a completed outcome or decision, not something beginning."
    } else if opening {
        "Open the chapter and end on a turn the next block can continue."
    } else {
        "Continue the scene from the last complete sentence."
    };
    let count = plan.len().max(1);
    rest.push_str(&format!(
        "\nTASK: Write block {} of {} (about {} words).\n{task} No chapter title, no headings, no\nsummary, no notes, no bullet points. Do not repeat the text above.\n",
        block + 1,
        count,
        block_target(settings, words, written)
    ));
    if let Some(banned) = banned_phrases_block(settings) {
        rest.push_str(&banned);
    }
    if !steering.trim().is_empty() {
        rest.push_str(&format!("\nSTEERING: {}\n", steering.trim()));
    }
    compose(settings, &story_head(story), &recap, &recent, &lore, &rest)
}

/// `trim_chars` adds an ellipsis, so enforce the hard cap after it.
fn cap_chars(text: &str, max: usize) -> String {
    let trimmed = trim_chars(text, max);
    if trimmed.chars().count() <= max {
        trimmed
    } else {
        trimmed.chars().take(max).collect()
    }
}

/// Remove the list marker a local model likes to put before a beat.
pub(crate) fn strip_marker(line: &str) -> &str {
    let mut text = line.trim();
    if let Some(rest) = text.strip_prefix("Block") {
        let rest = rest.trim_start();
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 {
            text = rest[digits..].trim_start();
            if let Some(value) = text.strip_prefix(':').or_else(|| text.strip_prefix('.')) {
                return value.trim();
            }
            return text;
        }
    }
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 {
        let rest = &text[digits..];
        if let Some(value) = rest.strip_prefix('.').or_else(|| rest.strip_prefix(')')) {
            return value.trim();
        }
    }
    if let Some(value) = text.strip_prefix('-').or_else(|| text.strip_prefix('*')) {
        return value.trim();
    }
    text
}

/// A `TITLE:` line, without its quotes and never longer than 80 characters.
fn title_line(line: &str) -> Option<String> {
    if !line.to_ascii_lowercase().starts_with("title:") {
        return None;
    }
    let raw = line.get(6..)?.trim();
    let raw = raw.trim_matches(|c: char| matches!(c, '"' | '\'' | '“' | '”' | '‘' | '’'));
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if raw.chars().count() <= 80 {
        Some(raw.to_string())
    } else {
        let mut clipped: String = raw.chars().take(79).collect();
        clipped.push('…');
        Some(clipped)
    }
}

/// An `ENDING:` line, without its quotes and never longer than 200 characters.
fn ending_line(line: &str) -> Option<String> {
    if !line.to_ascii_lowercase().starts_with("ending:") {
        return None;
    }
    let raw = line.get(7..)?.trim();
    let raw = raw.trim_matches(|c: char| matches!(c, '"' | '\'' | '“' | '”' | '‘' | '’'));
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    Some(cap_chars(raw, 200))
}

fn generic_beats(blocks: usize) -> Vec<String> {
    let defaults = [
        "Open the scene.",
        "Raise the complication.",
        "Deepen the conflict.",
        "Make the choice cost something.",
        "Bring the threads together.",
    ];
    (0..blocks)
        .map(|index| {
            if index + 1 == blocks {
                "Deepen the conflict."
            } else {
                defaults[index.min(defaults.len() - 1)]
            }
        })
        .map(str::to_string)
        .collect()
}

/// Read a local model's outline: one numbered line per block, and a title line
/// that never counts as a beat.
pub fn parse_plan(text: &str, blocks: usize) -> Plan {
    let blocks = blocks.max(1);
    let mut title = None;
    let mut ending = None;
    let mut beats = Vec::new();
    for line in text.replace("\r\n", "\n").replace('\r', "\n").lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.chars().count() >= 3 && line.chars().all(|c| c == '-') {
            break;
        }
        if let Some(value) = title_line(line) {
            if title.is_none() {
                title = Some(value);
            }
            continue;
        }
        if let Some(value) = ending_line(line) {
            if ending.is_none() {
                ending = Some(value);
            }
            continue;
        }
        let heading = line.trim_end_matches(':').to_ascii_uppercase();
        if heading == "PLAN" || heading == "CHAPTER PLAN" {
            continue;
        }
        beats.push(cap_chars(strip_marker(line), 400));
    }
    if beats.is_empty() {
        beats = generic_beats(blocks);
    }
    while beats.len() < blocks {
        beats.push("Continue the scene from the previous beat.".to_string());
    }
    if beats.len() > blocks {
        let extra = beats.split_off(blocks);
        if let Some(last) = beats.last_mut() {
            for beat in extra {
                *last = cap_chars(&format!("{last} {beat}"), 400);
            }
        }
    }
    Plan {
        title,
        ending,
        beats: beats
            .into_iter()
            .enumerate()
            .map(|(index, beat)| cap_chars(&format!("{}. {}", index + 1, beat), 400))
            .collect(),
    }
}

/// Cut a block back to its last complete sentence. A reply that runs into the
/// token limit must not leave a half sentence for the next block to trip over.
pub fn cut_to_sentence(text: &str) -> String {
    let trimmed = text.trim_end();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    let mut end = None;
    for (index, ch) in chars.iter().enumerate() {
        if matches!(ch, '.' | '!' | '?' | '…') {
            let mut after = index + 1;
            while after < chars.len()
                && matches!(chars[after], '"' | '\'' | ')' | ']' | '»' | '”' | '’')
            {
                after += 1;
            }
            end = Some(after);
        }
    }
    match end {
        Some(after) => chars[..after]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_string(),
        None => trimmed.to_string(),
    }
}

/// Join the finished blocks: one blank line between them, no doubled blanks.
pub fn assemble(parts: &[String]) -> String {
    let normalized: Vec<String> = parts
        .iter()
        .map(|part| {
            part.replace("\r\n", "\n")
                .replace('\r', "\n")
                .trim()
                .to_string()
        })
        .filter(|part| !part.is_empty())
        .collect();
    let mut out = String::new();
    let mut blank = false;
    for line in normalized.join("\n\n").lines() {
        if line.trim().is_empty() {
            blank = !out.is_empty();
        } else {
            if blank {
                out.push_str("\n\n");
                blank = false;
            } else if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(line.trim_end());
        }
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Library;

    #[test]
    fn block_count_uses_the_summary_block_size() {
        let settings = AiSettings::default();
        assert_eq!(block_count(2000, &settings), 2);
        assert_eq!(block_count(300, &settings), 1);
        assert_eq!(block_count(120_000, &settings), 12);
        assert_eq!(block_count(0, &settings), 1);
        let small = AiSettings {
            summary_block_size: 1000,
            ..Default::default()
        };
        assert_eq!(block_count(2000, &small), 2);
    }

    #[test]
    fn plan_parser_keeps_one_line_per_block() {
        let plan = parse_plan(
            "CHAPTER PLAN:\n1. Open with a question.\n2) Follow the tide out.\n\n- Find the door.\n* The bell answers.\n",
            4,
        );
        assert!(plan.title.is_none());
        assert_eq!(
            plan.beats,
            [
                "1. Open with a question.",
                "2. Follow the tide out.",
                "3. Find the door.",
                "4. The bell answers."
            ]
        );
    }

    #[test]
    fn plan_parser_reads_a_title_line() {
        let plan = parse_plan("Title: \"The Drowned Map\"\n1. Open the scene.\n", 1);
        assert_eq!(plan.title.as_deref(), Some("The Drowned Map"));
        assert_eq!(plan.beats, ["1. Open the scene."]);
        let long = format!("TITLE: '{}'", "x".repeat(100));
        let long = parse_plan(&long, 1);
        assert_eq!(long.title.unwrap().chars().count(), 80);
        assert!(!long.beats[0].contains("TITLE"));
    }

    #[test]
    fn plan_parser_without_a_title_line_returns_none() {
        let plan = parse_plan("1. Open the scene.\n2. Close on a turn.\n", 2);
        assert!(plan.title.is_none());
    }

    #[test]
    fn plan_parser_reads_an_ending_line() {
        let plan = parse_plan(
            "TITLE: The Salt Key\nENDING: \"Mira decides to follow the map.\"\n1. Open the scene.\n",
            1,
        );
        assert_eq!(plan.title.as_deref(), Some("The Salt Key"));
        assert_eq!(
            plan.ending.as_deref(),
            Some("Mira decides to follow the map.")
        );
        assert_eq!(plan.beats, ["1. Open the scene."]);
        assert!(!plan.beats[0].contains("ENDING"));
    }

    #[test]
    fn plan_parser_pads_and_merges() {
        let few = parse_plan("1. Only one beat.", 3);
        assert_eq!(
            few.beats,
            [
                "1. Only one beat.",
                "2. Continue the scene from the previous beat.",
                "3. Continue the scene from the previous beat."
            ]
        );
        let many = parse_plan("1. One.\n2. Two.\n3. Three.\n4. Four.", 2);
        assert_eq!(many.beats[0], "1. One.");
        assert_eq!(many.beats[1], "2. Two. Three. Four.");
        let long = parse_plan(
            &format!("1. {}\n2. {}", "x".repeat(500), "y".repeat(500)),
            2,
        );
        assert_eq!(long.beats[0].chars().count(), 400);
        assert_eq!(long.beats[1].chars().count(), 400);
    }

    #[test]
    fn plan_parser_falls_back_to_a_generic_plan() {
        let plan = parse_plan("", 3);
        assert!(plan.title.is_none());
        assert_eq!(plan.beats.len(), 3);
        assert_eq!(plan.beats[0], "1. Open the scene.");
        assert_eq!(plan.beats[2], "3. Deepen the conflict.");
    }

    #[test]
    fn plan_prompt_asks_for_a_title_only_when_empty() {
        let library = Library::sample();
        let story = &library.stories[0];
        let settings = AiSettings::default();
        let given = plan_prompt(story, &settings, Some("The Salt Road"), 1200, 1, "");
        assert!(
            given.contains(&format!("Plan chapter {} of", story.chapters.len())),
            "{given}"
        );
        assert!(given.contains("CHAPTER TITLE: The Salt Road"), "{given}");
        assert!(!given.contains("\"TITLE: <title>\""), "{given}");
        let empty = plan_prompt(story, &settings, Some("   "), 1200, 1, "");
        assert!(!empty.contains("CHAPTER TITLE"), "{empty}");
        assert!(empty.contains("\"TITLE: <title>\""), "{empty}");
    }

    #[test]
    fn plan_prompt_carries_the_bible_recent_summaries_and_lore() {
        let library = Library::sample();
        let story = &library.stories[0];
        let settings = AiSettings {
            summary_window: 2,
            ..Default::default()
        };
        let prompt = plan_prompt(story, &settings, Some("The Tide"), 2000, 2, "saltglass");
        assert!(prompt.contains("STORY: The Lantern Coast"), "{prompt}");
        assert!(
            prompt.contains("PREMISE: A cartographer returns"),
            "{prompt}"
        );
        assert!(prompt.contains("RECENT CHAPTER SUMMARIES"), "{prompt}");
        assert!(prompt.contains("Mira Vale"), "{prompt}");
        assert!(prompt.contains("Saltglass"), "{prompt}");
        assert!(prompt.contains("STEERING: saltglass"), "{prompt}");
        assert!(prompt.contains("about 2000 words"), "{prompt}");
        assert!(prompt.contains("2 blocks"), "{prompt}");
    }

    #[test]
    fn plan_prompt_uses_the_summary_window() {
        let library = Library::sample();
        // The production caller has already appended the empty new chapter.
        let mut story = library.stories[0].clone();
        let mut empty = story.chapters[0].clone();
        empty.key = "SAMPLE-099".to_string();
        empty.title = "The Salt Key".to_string();
        empty.body.clear();
        empty.summary.clear();
        story.chapters.push(empty);
        let settings = AiSettings {
            summary_window: 2,
            ..Default::default()
        };
        let prompt = plan_prompt(&story, &settings, None, 1000, 1, "");
        // Window 1: the last summarized chapter travels in full, everything
        // older is the recap. Without the off-by-one fix the empty new chapter
        // would push that summary into the recap.
        assert!(
            prompt.contains("STORY SO FAR (chapter 1, condensed)"),
            "{prompt}"
        );
        assert!(prompt.contains("RECENT CHAPTER SUMMARIES"), "{prompt}");
        assert!(prompt.contains("A House With No Door"), "{prompt}");
        assert!(prompt.contains("Mira finds her mother's house"), "{prompt}");
    }

    #[test]
    fn block_target_asks_only_for_the_rest() {
        let settings = AiSettings::default();
        assert_eq!(block_target(&settings, 2000, ""), 1200);
        let written = "word ".repeat(1100);
        assert_eq!(block_target(&settings, 2000, &written), 900);
        let nearly_done = "word ".repeat(1950);
        assert_eq!(block_target(&settings, 2000, &nearly_done), 120);
        assert_eq!(block_target(&settings, 500, ""), 500);
    }

    #[test]
    fn plan_prompt_asks_for_short_beats() {
        let library = Library::sample();
        let story = &library.stories[0];
        let settings = AiSettings::default();
        let prompt = plan_prompt(story, &settings, None, 2000, 2, "");
        assert!(prompt.contains("one short sentence of at"), "{prompt}");
        assert!(
            prompt.contains("25 words: one concrete action or discovery"),
            "{prompt}"
        );
    }

    #[test]
    fn plan_prompt_asks_for_a_resolved_ending() {
        let library = Library::sample();
        let story = &library.stories[0];
        let settings = AiSettings::default();
        let two = plan_prompt(story, &settings, None, 2000, 2, "");
        assert!(two.contains("ENDING:"), "{two}");
        assert!(two.contains("last beat delivers the ending"), "{two}");
        assert!(two.contains("cliffhanger"), "{two}");
        assert!(!two.contains("Each line says what happens"), "{two}");
        let one = plan_prompt(story, &settings, None, 2000, 1, "");
        assert!(
            one.contains("single beat must carry the whole chapter"),
            "{one}"
        );
    }

    #[test]
    fn block_prompt_closes_the_last_block() {
        let library = Library::sample();
        let story = &library.stories[0];
        let settings = AiSettings::default();
        let plan = vec![
            "1. Open the scene.".to_string(),
            "2. Bring the chapter to its close.".to_string(),
        ];
        let prompt = block_prompt(
            story,
            &settings,
            &plan,
            1,
            "Mira stepped inside.",
            "The Salt Key",
            "Mira decides to follow the map.",
            2000,
            "",
        );
        assert!(prompt.contains("This is the closing block"), "{prompt}");
        assert!(
            prompt.contains("CHAPTER ENDING: Mira decides to follow the map."),
            "{prompt}"
        );
        assert!(prompt.contains("Nothing new begins"), "{prompt}");
        assert!(prompt.contains("finished line"), "{prompt}");
        assert!(prompt.contains("cliffhanger"), "{prompt}");
        assert!(
            !prompt.contains("Continue the scene from the last complete sentence."),
            "{prompt}"
        );
    }

    #[test]
    fn block_prompt_closes_a_single_block() {
        let library = Library::sample();
        let story = &library.stories[0];
        let settings = AiSettings::default();
        let plan = vec!["1. The whole chapter.".to_string()];
        let prompt = block_prompt(story, &settings, &plan, 0, "", "", "", 2000, "");
        assert!(prompt.contains("Write the whole chapter"), "{prompt}");
    }

    #[test]
    fn block_prompt_carries_title_plan_beat_and_written_tail() {
        let library = Library::sample();
        let story = &library.stories[0];
        let settings = AiSettings::default();
        let plan = vec![
            "1. Open the scene.".to_string(),
            "2. Find the door.".to_string(),
            "3. Turn the key.".to_string(),
        ];
        let written = format!("{}THE END SENTENCE", "x".repeat(1300));
        let prompt = block_prompt(
            story,
            &settings,
            &plan,
            2,
            &written,
            "The Salt Road",
            "Mira follows the map.",
            3000,
            "slowly",
        );
        assert!(prompt.contains("CHAPTER TITLE: The Salt Road"), "{prompt}");
        assert!(prompt.contains("CHAPTER PLAN"), "{prompt}");
        assert!(prompt.contains("3. Turn the key."), "{prompt}");
        assert!(prompt.contains("ALREADY WRITTEN"), "{prompt}");
        assert!(prompt.contains("THE END SENTENCE"), "{prompt}");
        assert!(prompt.contains("Write block 3 of 3"), "{prompt}");
        assert!(prompt.contains("about 1200 words"), "{prompt}");
        assert!(!prompt.contains("put a fitting title"), "{prompt}");
    }

    #[test]
    fn block_prompt_opens_when_nothing_is_written() {
        let library = Library::sample();
        let story = &library.stories[0];
        let settings = AiSettings::default();
        let plan = vec![
            "1. Open with a question.".to_string(),
            "2. Bring the chapter to its close.".to_string(),
        ];
        let prompt = block_prompt(
            story,
            &settings,
            &plan,
            0,
            "  \n ",
            "The Salt Road",
            "",
            2000,
            "",
        );
        assert!(
            prompt.contains("(nothing yet — this is the opening block)"),
            "{prompt}"
        );
        assert!(
            prompt.contains("Open the chapter and end on a turn the next block can continue."),
            "{prompt}"
        );
        assert!(
            !prompt.contains("Continue the scene from the last complete sentence."),
            "{prompt}"
        );
        assert!(prompt.contains("Write block 1 of 2"), "{prompt}");
    }

    #[test]
    fn cut_to_sentence_drops_a_half_sentence() {
        assert_eq!(cut_to_sentence("One. Two. Three"), "One. Two.");
        let dialogue = "\"Thank you,\" she whispered against his skin.\n\n\"My Lady —\"\n\n\"Elara";
        assert_eq!(
            cut_to_sentence(dialogue),
            "\"Thank you,\" she whispered against his skin."
        );
    }

    #[test]
    fn cut_to_sentence_keeps_a_closing_quote() {
        assert_eq!(
            cut_to_sentence("He said, \"Wait.\" And then"),
            "He said, \"Wait.\""
        );
        assert_eq!(cut_to_sentence("Is it done? Yes"), "Is it done?");
    }

    #[test]
    fn cut_to_sentence_leaves_a_reply_without_a_full_stop() {
        assert_eq!(cut_to_sentence("No full stop here"), "No full stop here");
        assert_eq!(cut_to_sentence("   \n "), "");
    }

    #[test]
    fn assemble_joins_blocks_without_double_blank_lines() {
        let text = assemble(&[
            "First.\r\n\r\n".to_string(),
            "\nSecond.\n\n\n".to_string(),
            "  Third.  ".to_string(),
        ]);
        assert_eq!(text, "First.\n\nSecond.\n\nThird.");
    }
}
