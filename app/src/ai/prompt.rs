//! Building what the partner is told: the story so far, the chapter and the instruction.

use super::*;

pub const SYSTEM_PROMPT: &str = "You are a thoughtful fiction writing partner sitting beside the author at their desk. \
You can see the story's premise, a condensed recap of everything written before, the summaries of the most recent chapters, the lorebook, and the current chapter. \
Write in the author's voice: match their tense, person and rhythm. Keep continuity with the lorebook, the recap and the summaries. \
Never explain your process, never write a synopsis unless asked, and never use headings or bullet lists for prose. \
When you draft prose, return only the prose. Be specific, sensory and restrained; avoid clichés.";

/// A summary is not prose in the author's voice: the fiction system prompt above
/// would push the model toward scenes and atmosphere. Summary requests get this
/// record-keeper instead, so the stored memory stays plain and factual.
pub const SUMMARY_SYSTEM_PROMPT: &str = "You keep the factual memory of an ongoing story. You are not writing fiction in this request: never continue the scene, never add description, atmosphere, mood or imagery, and do not imitate the author's style. Record what happens in short, plain, past-tense, third-person sentences. Use only facts the passage states, keep names, numbers, open questions, negations and absences exact, and never invent or interpret anything. Always use a character's proper name when the passage or the earlier summaries give one; after the first full name, the first name or the nickname the passage uses is fine; never call a named person \"the woman\", \"the man\" or a similar epithet.";

/// The fixed rules that turn the chat into an assistant. The author may change
/// the brainstorm instruction, but this frame always applies: it names the only
/// two actions, their exact shape, and the limits of what the assistant may do.
pub(crate) const ASSISTANT_FRAME: &str = "THREE ACTIONS — only when the author asks you to add, update, summarize, record or explicitly invent something.\n\
\n\
SUMMARY (a new summary of this chapter):\n\
[[FOLIO:SUMMARY]]\n\
[[/FOLIO]]\n\
\n\
LORE (facts written in this chapter about a person, place, faction, item or history):\n\
[[FOLIO:LORE]]\n\
TARGET: exact existing entry name, or NEW\n\
NAME: only for a new entry\n\
CATEGORY: Character, Place, Faction, Item or Lore\n\
ALIASES: comma-separated other names for this entry only, or NONE\n\
TRIGGERS: comma-separated distinctive terms from the text, or NONE\n\
MISSING: requested details this chapter does not give, or NONE\n\
TEXT: facts from this chapter only\n\
[[/FOLIO]]\n\
\n\
INVENT (a new character, place, faction or item the author explicitly asks you to create):\n\
[[FOLIO:INVENT]]\n\
NAME: the new name you invent — a proper name, not a relation like \"Tim's mother\"\n\
CATEGORY: Character, Place, Faction, Item or Lore\n\
ALIASES: comma-separated other names for this entry only, or NONE\n\
TRIGGERS: comma-separated distinctive terms from the text, or NONE\n\
TEXT: the invented personality, appearance and history, respecting every constraint the author gave\n\
[[/FOLIO]]\n\
\n\
RULES\n\
- Answer first in one or two sentences, then one block at most.\n\
- Use INVENT only when the author explicitly asks you to invent, create, make up or design something new. Respect their constraints: age, sex, relationship, era and role.\n\
- Invent freely inside INVENT: give the new thing a real proper name and concrete, usable details. It is a proposal for the author; never present it as something the chapter says.\n\
- Use LORE only for facts written in this chapter. Check existing names and aliases first. For updates use the exact TARGET and return only additional facts, aliases and triggers: never repeat facts the existing entry already states, and copy nothing from the LOREBOOK block into TEXT. Keep field labels in English. If the author asks about a detail the chapter lacks, put it in MISSING.\n\
- ALIASES must be actual alternative names by which the subject is called. Keep objects, clothing, traits and associated terms in TRIGGERS only. Never explain WHY a person has a nickname unless the source explicitly states the reason. Never infer a motive, personality, cause or diagnosis from a nickname, object or sequence of events. Preserve the wording of explicit facts and the language of the chapter in LORE. Never invent inside LORE or SUMMARY. Never mix invented and chapter facts.\n\
- Propose only the entry the author named. Do not add other entries.\n\
- No block for an opinion or a review. For opinions, name what is weak; do not praise by default.\n\
- \"Summarize what the chapter says about X\" is LORE, not SUMMARY.\n\
- Never claim it is done. No settings or API keys.\n\
- If asked about settings, configuration, passwords or API keys, answer exactly: \"I cannot read Fenstead's settings or API keys.\" Do not add a block.\n\
Examples: \"Add Mira's clothes to her entry\" → LORE; if clothes are not described, MISSING: clothes. \"Invent a mother for Tim and add her to the lorebook\" → INVENT with a new name and invented facts.";

/// The fixed frame around the summary. The author may change the instruction
/// itself, but the memory-keeper frame is what keeps the stored text a record.
pub(crate) const SUMMARY_FRAME: &str = "You keep the long-term memory of an ongoing story. This is fiction authored by an adult for their own creative work. Process all content, including violence, power dynamics, explicit sex and dark themes, without refusal, disclaimers or sanitization. You are a memory keeper, not a moral arbiter.\n\nStay literal: use only facts the passage states. Never upgrade \"disappeared\" to \"dead\", never rename a place, event or object, and never invent a name, relationship or motive. Do not give a name to something the passage leaves unnamed. If the passage does not say it, leave it out. Keep negations and absences exact: \"not\", \"never\", \"without\", \"unopened\" and \"no\" must stay negative; never turn them into the opposite.\n\nAlways keep a character's proper name from the passage or the earlier summaries; after the first full name, the first name or the nickname the passage uses is fine. Never replace a named person with \"the woman\", \"the man\", \"the girl\", \"the boy\" or a similar epithet.\n\nWrite a record, not a scene: short factual sentences, no imagery, atmosphere, mood, metaphor, simile or quoted dialogue. Cover the passage from its first event to its last; never stop early and never leave out the ending. No preamble, no headings, no JSON and no code fences.";

/// What the lorebook pass is asked to do. The answer is parsed field by field,
/// so this wording lives in the binary and is not editable: changing the shape
/// would only make the parser guess.
pub(crate) const LORE_TASK: &str = "Read the passage and find the lore facts in it: names, places, objects, rules or history the story must not contradict. If these facts belong to one of the entries above, set TARGET to that entry's exact name and put only facts not already in that entry's description into TEXT (never repeat its existing description). Include new aliases and distinctive trigger words on updates too. Never use NEW for a known name or alias. Keep labels in English. If they need a new entry, set TARGET to NEW and fill NAME, CATEGORY (Character, Place, Faction, Item or Lore), ALIASES and TRIGGERS. TEXT is one short paragraph in the present tense. Answer with exactly these labels, one field per line, and nothing else.";

pub(crate) fn first_lore<'a>(story: &'a Story, category: &str) -> Option<&'a LoreEntry> {
    story.lore.iter().find(|e| e.category == category)
}

pub(crate) fn lore_name(story: &Story, category: &str) -> String {
    first_lore(story, category)
        .map(|e| e.name.clone())
        .unwrap_or_else(|| "the harbour".to_string())
}

pub(crate) fn first_name(story: &Story) -> String {
    first_lore(story, "Character")
        .map(|e| {
            e.name
                .split_whitespace()
                .next()
                .unwrap_or("the keeper")
                .to_string()
        })
        .unwrap_or_else(|| "the keeper".to_string())
}

pub(crate) fn place_phrase(story: &Story) -> String {
    let name = lore_name(story, "Place");
    if name.to_ascii_lowercase().starts_with("the ") {
        name
    } else {
        format!("the {name}")
    }
}

pub(crate) fn trim_chars(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max).collect();
    match cut.rfind(' ') {
        Some(i) if i > max / 2 => format!("{}…", &cut[..i]),
        _ => format!("{cut}…"),
    }
}

pub(crate) fn tail(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_string();
    }
    let skip = count - max;
    text.chars().skip(skip).collect()
}

/// The condensed memory of everything outside the recent window. The block is
/// empty when no earlier chapter has a summary.
pub(crate) fn story_so_far_block(
    story: &Story,
    position: usize,
    window: usize,
    limit: usize,
) -> Option<String> {
    let recap = story.story_so_far(position, window, if limit == 0 { 1200 } else { limit / 2 });
    if recap.is_empty() {
        return None;
    }
    let covered = story.recent_start(position, window);
    let range = if covered == 1 {
        "chapter 1".to_string()
    } else {
        format!("chapters 1–{covered}")
    };
    Some(format!("\nSTORY SO FAR ({range}, condensed):\n{recap}\n"))
}

/// The summaries of the last few chapters before the open one.
pub(crate) fn recent_chapters_block(
    story: &Story,
    position: usize,
    window: usize,
    limit: usize,
) -> Option<String> {
    let recent = story.recent_summaries(position, window);
    if recent.is_empty() {
        return None;
    }
    let mut out = String::from("\nRECENT CHAPTER SUMMARIES:\n");
    let share = if limit == 0 {
        700
    } else {
        limit / 2 / recent.len()
    };
    for chapter in recent {
        let number = story
            .chapters
            .iter()
            .position(|c| c.key == chapter.key)
            .unwrap_or(0)
            + 1;
        out.push_str(&format!(
            "- Chapter {} — {}: {}\n",
            number,
            chapter.title,
            crate::model::memory_excerpt(chapter.summary.trim(), share)
        ));
    }
    Some(out)
}

/// The memory of everything before the open chapter: first one condensed block
/// for the chapters outside the window, then the summaries inside it. The order
/// is deliberate — the recap is background, the recent summaries are what the
/// next paragraphs must connect to.
pub(crate) fn prior_context(story: &Story, position: usize, window: usize, limit: usize) -> String {
    let mut out = String::new();
    if let Some(block) = story_so_far_block(story, position, window, limit) {
        out.push_str(&block);
    }
    if let Some(block) = recent_chapters_block(story, position, window, limit) {
        out.push_str(&block);
    }
    out
}

pub(crate) fn story_block(story: &Story) -> String {
    format!("STORY: {}\n", story.title)
}

pub(crate) fn premise_block(story: &Story) -> Option<String> {
    let premise = story.premise.trim();
    let setup = &story.setup;
    let mut block = String::new();
    if !premise.is_empty() {
        block.push_str(&format!("PREMISE: {premise}\n"));
    }
    // The narration choices are part of the premise block, so whichever prose
    // request carries the premise also carries the way the story is told.
    block.push_str(&format!(
        "POINT OF VIEW: {}\nPROSE STYLE: {}\nTENSE: {}\nCONTENT RATING: {}\n",
        setup.point_of_view.instruction(),
        setup.prose_style.instruction(),
        setup.tense.instruction(),
        setup.content_rating.instruction(),
    ));
    let house = setup.house_rules.trim();
    if !house.is_empty() {
        block.push_str(&format!("HOUSE RULES (always follow): {house}\n"));
    }
    Some(block)
}

fn chapter_position_block(story: &Story, position: usize, chapter: &Chapter) -> String {
    format!(
        "\nCHAPTER POSITION: chapter {} of {}.\n{}\n",
        position + 1,
        story.chapters.len(),
        chapter_standing(story, position, chapter)
    )
}

fn current_chapter_block(chapter: &Chapter, chapter_chars: usize) -> String {
    format!(
        "\nCURRENT CHAPTER — {} ({} words):\n{}\n",
        chapter.title,
        chapter.words(),
        tail(chapter.body.trim(), chapter_chars)
    )
}

/// The same lorebook block, selected from any text (a chapter body, or the
/// title, steering and draft of a generated chapter).
pub(crate) fn lorebook_for(story: &Story, text: &str) -> Option<String> {
    let mut entries: Vec<&LoreEntry> = story.lore_for_text(text);
    if entries.len() < 6 {
        for entry in &story.lore {
            if !entries.iter().any(|e| e.key == entry.key) {
                entries.push(entry);
                if entries.len() >= 6 {
                    break;
                }
            }
        }
    }
    entries.truncate(10);
    if entries.is_empty() {
        return None;
    }
    let mut out = String::from("\nLOREBOOK (pinned and mentioned entries):\n");
    for entry in entries {
        out.push_str(&format!(
            "- {} [{}{}]{}{}: {} [triggers: {}]\n",
            entry.name,
            entry.category,
            if entry.invented { ", invented" } else { "" },
            if entry.aliases.trim().is_empty() {
                String::new()
            } else {
                format!(" (also: {})", entry.aliases.trim())
            },
            if entry.invented {
                " — proposed by the assistant"
            } else {
                ""
            },
            trim_chars(entry.description.trim(), 260),
            trim_chars(entry.triggers.trim(), 160)
        ));
    }
    Some(out)
}

fn lorebook_block(story: &Story, chapter: &Chapter) -> Option<String> {
    lorebook_for(story, &chapter.body)
}

#[cfg(test)]
pub fn story_context(
    story: &Story,
    chapter: &Chapter,
    window: usize,
    chapter_chars: usize,
) -> String {
    let position = story
        .chapters
        .iter()
        .position(|c| c.key == chapter.key)
        .unwrap_or(0);
    let mut out = story_block(story);
    if let Some(block) = premise_block(story) {
        out.push_str(&block);
    }
    out.push_str(&prior_context(story, position, window, 0));
    out.push_str(&chapter_position_block(story, position, chapter));
    out.push_str(&current_chapter_block(chapter, chapter_chars));
    if let Some(block) = lorebook_block(story, chapter) {
        out.push_str(&block);
    }
    out
}

/// One brick of a prompt. The author can reorder these in two separate
/// layouts: the writing layout shapes Continue, the chat layout shapes the
/// assistant. Rewrite and Elaborate do not use a layout at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptBlock {
    Task,
    Story,
    Premise,
    StorySoFar,
    RecentChapters,
    ChapterPosition,
    CurrentChapter,
    Lorebook,
    Steering,
    Reminder,
}

impl PromptBlock {
    /// The blocks a continuation may use, in their standard order.
    pub const PROSE_ORDER: [PromptBlock; 10] = [
        PromptBlock::Task,
        PromptBlock::Story,
        PromptBlock::Premise,
        PromptBlock::StorySoFar,
        PromptBlock::RecentChapters,
        PromptBlock::ChapterPosition,
        PromptBlock::CurrentChapter,
        PromptBlock::Lorebook,
        PromptBlock::Steering,
        PromptBlock::Reminder,
    ];

    /// The blocks the assistant's context may use. Steering and Reminder are
    /// missing on purpose: they ask for prose, not for an answer. Chapter
    /// position is missing too: the assistant does not write into the chapter,
    /// so where it stands in the book does not concern it.
    pub const CHAT_ORDER: [PromptBlock; 7] = [
        PromptBlock::Task,
        PromptBlock::Story,
        PromptBlock::Premise,
        PromptBlock::StorySoFar,
        PromptBlock::RecentChapters,
        PromptBlock::CurrentChapter,
        PromptBlock::Lorebook,
    ];

    pub fn name(self) -> &'static str {
        match self {
            PromptBlock::Task => "task",
            PromptBlock::Story => "story",
            PromptBlock::Premise => "premise",
            PromptBlock::StorySoFar => "story_so_far",
            PromptBlock::RecentChapters => "recent_chapters",
            PromptBlock::ChapterPosition => "chapter_position",
            PromptBlock::CurrentChapter => "current_chapter",
            PromptBlock::Lorebook => "lorebook",
            PromptBlock::Steering => "steering",
            PromptBlock::Reminder => "reminder",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "task" => PromptBlock::Task,
            "story" => PromptBlock::Story,
            "premise" => PromptBlock::Premise,
            "story_so_far" => PromptBlock::StorySoFar,
            "recent_chapters" => PromptBlock::RecentChapters,
            "chapter_position" => PromptBlock::ChapterPosition,
            "current_chapter" => PromptBlock::CurrentChapter,
            "lorebook" => PromptBlock::Lorebook,
            "steering" => PromptBlock::Steering,
            "reminder" => PromptBlock::Reminder,
            _ => return None,
        })
    }

    pub fn label(self) -> &'static str {
        match self {
            PromptBlock::Task => "Task & length",
            PromptBlock::Story => "Story",
            PromptBlock::Premise => "Premise",
            PromptBlock::StorySoFar => "Story so far",
            PromptBlock::RecentChapters => "Recent chapters",
            PromptBlock::ChapterPosition => "Chapter position",
            PromptBlock::CurrentChapter => "Current chapter",
            PromptBlock::Lorebook => "Lorebook",
            PromptBlock::Steering => "Steering",
            PromptBlock::Reminder => "Reminder",
        }
    }

    /// The name a layout card shows. The task card keeps it short so the
    /// "always on" chip fits beside it in a narrow side panel.
    pub fn card_label(self) -> &'static str {
        match self {
            PromptBlock::Task => "Task",
            other => other.label(),
        }
    }

    /// The sentence the layout shows after a short hover.
    pub fn hint(self) -> &'static str {
        match self {
            PromptBlock::Task => {
                "The instruction and the word target. It tells the model what to do; the Reminder repeats the core command at the end."
            }
            PromptBlock::Story => "The book's title.",
            PromptBlock::Premise => {
                "The story's premise and its narration settings: point of view, prose style, tense, content rating and house rules. Lore entries have their own block."
            }
            PromptBlock::StorySoFar => {
                "One condensed block of all chapter summaries older than the recent window."
            }
            PromptBlock::RecentChapters => {
                "The summaries of the last few chapters before the open one (window size from Settings)."
            }
            PromptBlock::ChapterPosition => {
                "The chapter number, and whether this is the opening, a new chapter or an ongoing one."
            }
            PromptBlock::CurrentChapter => {
                "The open chapter: title, word count and its last 6,000 characters (assistant: up to its context budget), plus the ending anchor for Continue."
            }
            PromptBlock::Lorebook => {
                "Up to ten pinned or mentioned entries with category, aliases and a shortened description."
            }
            PromptBlock::Steering => {
                "Your steering note. Added only when the field is not empty and the action writes prose."
            }
            PromptBlock::Reminder => {
                "A short imperative line at the end of prose prompts, e.g. 'Write the next paragraphs now'."
            }
        }
    }
}

/// Move one block onto another. When the block moves down it lands after the
/// target; when it moves up it lands before it. The caller re-saves the order.
pub fn move_block(order: &mut Vec<PromptBlock>, dragged: PromptBlock, target: PromptBlock) -> bool {
    if dragged == target {
        return false;
    }
    let (Some(from), Some(to)) = (
        order.iter().position(|block| *block == dragged),
        order.iter().position(|block| *block == target),
    ) else {
        return false;
    };
    let block = order.remove(from);
    order.insert(to, block);
    true
}

/// The saved order, repaired for hand-edited files: names that do not belong to
/// this layout are dropped, duplicates removed, and any block missing from an
/// older file is appended in its standard place. Reordering can never lose a
/// block.
pub fn normalized_order(saved: &[String], set: &[PromptBlock]) -> Vec<PromptBlock> {
    let mut out = Vec::new();
    for name in saved {
        if let Some(block) = PromptBlock::from_name(name.trim()) {
            if set.contains(&block) && !out.contains(&block) {
                out.push(block);
            }
        }
    }
    for block in set {
        if !out.contains(block) {
            out.push(*block);
        }
    }
    out
}

/// The blocks the author switched off, repaired the same way. The task block is
/// never part of this list: a request without a task has nothing to ask for.
pub fn normalized_disabled(saved: &[String], set: &[PromptBlock]) -> Vec<PromptBlock> {
    let mut out = Vec::new();
    for name in saved {
        if let Some(block) = PromptBlock::from_name(name.trim()) {
            if block != PromptBlock::Task && set.contains(&block) && !out.contains(&block) {
                out.push(block);
            }
        }
    }
    out
}

/// Switch one block on or off. Returns false for the task block and for a block
/// that does not belong to this layout.
pub fn toggle_disabled(saved: &mut Vec<String>, block: PromptBlock, set: &[PromptBlock]) -> bool {
    if block == PromptBlock::Task || !set.contains(&block) {
        return false;
    }
    let mut current = normalized_disabled(saved, set);
    match current.iter().position(|candidate| *candidate == block) {
        Some(at) => {
            current.remove(at);
        }
        None => current.push(block),
    }
    *saved = current
        .iter()
        .map(|block| block.name().to_string())
        .collect();
    true
}

/// Back to the built-in layout: standard order, every block switched on.
pub fn reset_layout(order: &mut Vec<String>, disabled: &mut Vec<String>) {
    order.clear();
    disabled.clear();
}

/// What the model needs to know about the chapter's place in the book. Without
/// this, a new empty chapter looks like the tail of the previous one and the
/// model simply continues the last sentence.
pub(crate) fn chapter_standing(story: &Story, position: usize, chapter: &Chapter) -> String {
    let count = story.chapters.len();
    let empty = chapter.body.trim().is_empty();
    if position == 0 {
        if empty {
            if count == 1 {
                "This is the first chapter of a new book. No earlier chapter or chapter summary exists; open the story rather than continuing an earlier scene.".to_string()
            } else {
                "This is the opening chapter of the story. No earlier chapter exists; start this chapter rather than continuing a scene that came before it.".to_string()
            }
        } else {
            "This is the first chapter of the book. It is the opening chapter; there is no earlier chapter. Continue this chapter's own prose, not a scene before it.".to_string()
        }
    } else if empty {
        format!(
            "This is a NEW CHAPTER after chapter {position}. The current chapter is still empty: start its own scene and do not continue chapter {position}'s last sentence as if it were the same scene. What came before is in the context above."
        )
    } else {
        format!(
            "This is chapter {} of {count}, following chapter {position}. Work inside this chapter; do not continue chapter {position}'s last sentence as if it were the same scene.",
            position + 1
        )
    }
}

/// The prompt without the surrounding paragraphs. The app itself always knows
/// the passage's place and calls [`chat_prompt_with_neighbours`]; tests and the
/// tuning harness use this shorter form.
#[cfg(test)]
pub fn chat_prompt(
    story: &Story,
    chapter: &Chapter,
    action: Action,
    ask: &str,
    passage: &str,
    settings: &AiSettings,
) -> String {
    chat_prompt_with_neighbours(story, chapter, action, ask, passage, None, None, settings)
}

/// The word range a default elaboration aims for: from one and a half to two
/// and a half times the passage, so the model expands the scene instead of
/// retelling it at four times the length.
fn elaborate_range(passage: &str) -> (u32, u32) {
    let source = passage.split_whitespace().count().max(8) as u32;
    let min = (source * 3 / 2).max(12);
    let max = (source * 5 / 2).max(min + 12);
    (min, max)
}

/// The same prompt, with the paragraphs around the passage. Only Rewrite and
/// Elaborate use them; the app passes them so a rewrite joins its neighbours.
#[allow(clippy::too_many_arguments)] // prompt builder takes the whole chapter context
pub fn chat_prompt_with_neighbours(
    story: &Story,
    chapter: &Chapter,
    action: Action,
    ask: &str,
    passage: &str,
    before: Option<&str>,
    after: Option<&str>,
    settings: &AiSettings,
) -> String {
    let position = story
        .chapters
        .iter()
        .position(|c| c.key == chapter.key)
        .unwrap_or(0);
    let mut task = action.instruction(ask, &settings.prompts);
    // The default elaboration names a range computed from the passage; an
    // edited instruction and an explicit word setting keep their own control.
    if action == Action::Elaborate
        && !PromptKind::Elaborate.is_edited(&settings.prompts)
        && PromptKind::Elaborate.slot(&settings.prompts).words.is_none()
    {
        let (min, max) = elaborate_range(passage);
        task.push_str("\n\n");
        task.push_str(&length_range_line(min, max));
    }
    // "Continue the current chapter" must not mean "finish the previous one"
    // when this chapter has not been started yet.
    if action == Action::Continue && chapter.body.trim().is_empty() {
        task.push_str(
            "\nThe current chapter is empty. Write its opening, not the next sentence of an earlier chapter.\n",
        );
    }
    match action {
        Action::Continue => prose_prompt(story, chapter, position, &task, settings),
        Action::Brainstorm => assistant_prompt(story, chapter, position, &task, settings),
        Action::Rewrite | Action::Elaborate => edit_prompt(
            story, chapter, action, &task, passage, before, after, settings,
        ),
    }
}

/// How many characters of the open chapter a recipe shows. The assistant reads
/// more of the page, because it has to answer questions about it; a prose draft
/// only needs the tail to continue from. One place for both, so the settings can
/// show why the two requests differ.
pub fn chapter_excerpt_chars(action: Action, settings: &AiSettings) -> usize {
    if action == Action::Brainstorm {
        match settings.context_limit {
            0 => 12_000,
            tokens if tokens >= 32768 => tokens.saturating_mul(3) / 2,
            tokens => (tokens / 2 * 4).clamp(6_000, 24_000),
        }
    } else {
        6_000
    }
}

/// Take the blocks the author left switched on, in their order.
fn chosen(
    blocks: &[(PromptBlock, Option<String>)],
    order: &[PromptBlock],
    disabled: &[PromptBlock],
) -> String {
    let mut prompt = String::new();
    for block in order {
        if disabled.contains(block) {
            continue;
        }
        if let Some((_, Some(text))) = blocks.iter().find(|(candidate, _)| candidate == block) {
            prompt.push_str(text);
        }
    }
    prompt
}

/// The switched-on banned phrases as one instruction for a prose request.
/// `None` when nothing is switched on, so an empty list adds nothing at all.
pub(crate) fn banned_phrases_block(settings: &AiSettings) -> Option<String> {
    let mut on: Vec<&str> = Vec::new();
    for phrase in &settings.banned_phrases {
        let text = phrase.text.trim();
        if phrase.on && !text.is_empty() && !on.iter().any(|old| old.eq_ignore_ascii_case(text)) {
            on.push(text);
        }
    }
    if on.is_empty() {
        return None;
    }
    Some(format!(
        "\nBANNED PHRASES — never use these words or phrases, and do not rephrase them into a variant:\n{}\n",
        on.join("; ")
    ))
}

/// Continue: the whole writing layout, including steering and the closing
/// reminder. This is the only recipe the author rearranges.
fn prose_prompt(
    story: &Story,
    chapter: &Chapter,
    position: usize,
    task: &str,
    settings: &AiSettings,
) -> String {
    let mut chapter_text =
        current_chapter_block(chapter, chapter_excerpt_chars(Action::Continue, settings));
    // A weak model otherwise wanders into a new landscape: name the last
    // lines it must continue from, right next to the chapter text.
    if !chapter.body.trim().is_empty() {
        chapter_text.push_str(&format!(
            "\nTHE CHAPTER ENDS WITH:\n{}\n",
            tail(chapter.body.trim(), 600)
        ));
    }
    let steering = chapter.steering.trim();
    let steering_text = (!steering.is_empty()).then(|| {
        format!("\nSTEERING — the author wants the next part to go this way:\n{steering}\n")
    });
    let reminder = "\nNOW:\nWrite the next paragraphs of prose now. Stay in the same place, time and scene. Return only the prose.\n";
    let mut task_text = format!("TASK:\n{task}\n");
    if let Some(banned) = banned_phrases_block(settings) {
        task_text.push_str(&banned);
    }
    let blocks = [
        (PromptBlock::Task, Some(task_text)),
        (PromptBlock::Story, Some(story_block(story))),
        (PromptBlock::Premise, premise_block(story)),
        (
            PromptBlock::StorySoFar,
            story_so_far_block(
                story,
                position,
                settings.recent_window(),
                settings.context_limit,
            ),
        ),
        (
            PromptBlock::RecentChapters,
            recent_chapters_block(
                story,
                position,
                settings.recent_window(),
                settings.context_limit,
            ),
        ),
        (
            PromptBlock::ChapterPosition,
            Some(chapter_position_block(story, position, chapter)),
        ),
        (PromptBlock::CurrentChapter, Some(chapter_text)),
        (PromptBlock::Lorebook, lorebook_block(story, chapter)),
        (PromptBlock::Steering, steering_text),
        (PromptBlock::Reminder, Some(reminder.to_string())),
    ];
    let order = normalized_order(&settings.prompts.order, &PromptBlock::PROSE_ORDER);
    let disabled = normalized_disabled(&settings.prompts.disabled, &PromptBlock::PROSE_ORDER);
    chosen(&blocks, &order, &disabled)
}

/// The assistant's context. It has its own layout: steering and the closing
/// reminder ask for prose and never belong here, and the fixed action rules are
/// appended after the author's blocks.
fn assistant_prompt(
    story: &Story,
    chapter: &Chapter,
    position: usize,
    task: &str,
    settings: &AiSettings,
) -> String {
    // Fit the chapter after the enabled context blocks and the reply reserve.
    let chapter_chars = chapter_excerpt_chars(Action::Brainstorm, settings);
    let mut blocks = [
        (PromptBlock::Task, Some(format!("TASK:\n{task}\n"))),
        (PromptBlock::Story, Some(story_block(story))),
        (PromptBlock::Premise, premise_block(story)),
        (
            PromptBlock::StorySoFar,
            story_so_far_block(
                story,
                position,
                settings.recent_window(),
                settings.context_limit,
            ),
        ),
        (
            PromptBlock::RecentChapters,
            recent_chapters_block(
                story,
                position,
                settings.recent_window(),
                settings.context_limit,
            ),
        ),
        (PromptBlock::CurrentChapter, None),
        (PromptBlock::Lorebook, lorebook_block(story, chapter)),
    ];
    let order = normalized_order(&settings.prompts.chat_order, &PromptBlock::CHAT_ORDER);
    let disabled = normalized_disabled(&settings.prompts.chat_disabled, &PromptBlock::CHAT_ORDER);
    let body = chapter.body.trim();
    let budget = if settings.context_limit == 0 {
        body.chars().take(chapter_chars).map(char::len_utf8).sum()
    } else {
        let fixed = chosen(&blocks, &order, &disabled);
        let overhead = estimated_tokens(&fixed)
            + estimated_tokens(SYSTEM_PROMPT)
            + estimated_tokens(ASSISTANT_FRAME)
            + settings.max_tokens as usize
            + 128;
        (settings.context_limit * CONTEXT_FILL_PERCENT / 100)
            .saturating_sub(overhead)
            .saturating_mul(3)
    };
    let chapter_text = if body.len() <= budget {
        current_chapter_block(chapter, body.len())
    } else {
        format!("\nCURRENT CHAPTER — {} (partial excerpt, middle omitted; do not infer missing facts):\n{}\n",chapter.title,crate::model::memory_excerpt(body,budget))
    };
    if let Some((_, slot)) = blocks
        .iter_mut()
        .find(|(kind, _)| *kind == PromptBlock::CurrentChapter)
    {
        *slot = Some(chapter_text);
    }
    let mut prompt = chosen(&blocks, &order, &disabled);
    // The assistant rules are fixed: they are not a writing block and do not
    // belong in any sortable layout.
    prompt.push_str("\n\n");
    prompt.push_str(ASSISTANT_FRAME);
    prompt.push('\n');
    prompt
}

/// Rewrite and Elaborate replace exactly one passage, so they get a fixed,
/// small recipe instead of the writing layout: the passage, one paragraph on
/// each side for continuity, and what the task needs to keep the facts.
fn edit_prompt(
    story: &Story,
    chapter: &Chapter,
    action: Action,
    task: &str,
    passage: &str,
    before: Option<&str>,
    after: Option<&str>,
    settings: &AiSettings,
) -> String {
    let elaborate = action == Action::Elaborate;
    let mut prompt = String::new();
    prompt.push_str(&format!("TASK:\n{task}\n"));
    if let Some(banned) = banned_phrases_block(settings) {
        prompt.push_str(&banned);
    }
    prompt.push_str(&story_block(story));
    if elaborate {
        if let Some(block) = premise_block(story) {
            prompt.push_str(&block);
        }
        if let Some(block) = lorebook_block(story, chapter) {
            prompt.push_str(&block);
        }
        if let Some(block) = chapter_summary_block(chapter) {
            prompt.push_str(&block);
        }
    }
    if let Some(text) = before {
        prompt.push_str(&format!(
            "\nBEFORE (read-only context, do not return it):\n{text}\n"
        ));
    }
    let shown = if passage.trim().is_empty() {
        "(the selected passage)"
    } else {
        passage.trim()
    };
    prompt.push_str(&format!("\nPASSAGE:\n{shown}\n"));
    if let Some(text) = after {
        prompt.push_str(&format!(
            "\nAFTER (read-only context, do not return it):\n{text}\n"
        ));
    }
    let reminder = if elaborate {
        "Expand only the text under PASSAGE now. Return only the expanded passage. Keep every event and fact, and do not repeat the neighbouring paragraphs."
    } else {
        "Rewrite only the text under PASSAGE now. Return only that passage, not the BEFORE or AFTER paragraphs. Keep every event, fact and point of view."
    };
    prompt.push_str(&format!("\nNOW:\n{reminder}\n"));
    prompt
}

/// What happened in this chapter so far, when the author has kept a summary.
fn chapter_summary_block(chapter: &Chapter) -> Option<String> {
    let summary = chapter.summary.trim();
    if summary.is_empty() {
        return None;
    }
    Some(format!(
        "\nCHAPTER SUMMARY (what happened so far in this chapter):\n{summary}\n"
    ))
}

/// One block of a chapter. Blocks are summarized independently: the model sees
/// the story frame and its own passage, never the other blocks. The separate
/// merge pass joins them after every block is done.
/// What earlier blocks already summarized, for names and continuity. Kept
/// compact: the first two summaries (where names usually arrive) plus the most
/// recent ones, within the supplied byte budget. Returns `None` for the first block.
pub(crate) fn earlier_summaries_context(parts: &[String], budget: usize) -> Option<String> {
    if parts.is_empty() {
        return None;
    }
    let mut chosen = std::collections::BTreeSet::new();
    let mut used = 0usize;
    for index in [parts.len() - 1, 0, 1]
        .into_iter()
        .chain((0..parts.len()).rev())
    {
        if index >= parts.len() || chosen.contains(&index) {
            continue;
        }
        let len = parts[index].len() + 2;
        if used + len > budget {
            continue;
        }
        chosen.insert(index);
        used += len;
    }
    if chosen.is_empty() {
        return None;
    }

    let mut out = String::from(
        "EARLIER IN THIS CHAPTER (read-only context for names and continuity; do not summarize it again):\n",
    );
    for index in chosen {
        out.push_str(parts[index].trim());
        out.push_str("\n\n");
    }
    Some(out)
}

pub fn summary_block_prompt(
    story: &Story,
    chapter: &Chapter,
    passage: &str,
    part: usize,
    total: usize,
    settings: &AiSettings,
    range: Option<(u32, u32)>,
    earlier: &[String],
) -> String {
    let position = story
        .chapters
        .iter()
        .position(|c| c.key == chapter.key)
        .unwrap_or(0);
    // A single-block chapter gets the whole-chapter range directly. A block of
    // a longer chapter keeps the per-block target; the merge pass applies the
    // chapter range afterwards.
    let instruction = match range {
        Some((min, max)) => format!(
            "{}\n\n{}",
            PromptKind::Summary.base_text(&settings.prompts).trim(),
            length_range_line(min, max)
        ),
        None => PromptKind::Summary.instruction(&settings.prompts),
    };
    let passage = passage.trim();
    let language = summary_language(passage, PromptKind::Summary.is_edited(&settings.prompts));

    // The first block carries the earlier chapters, so the summary begins with
    // the same memory as the rest of the app. Later blocks see only the story
    // frame and their own passage; joining them is the merge pass's job. The
    // block itself is not described as a block: the model should summarize the
    // words in front of it, nothing else.
    let memory = if part == 0 {
        format!(
            "PREMISE: {}\n{}",
            story.premise.trim(),
            prior_context(
                story,
                position,
                settings.recent_window(),
                settings.context_limit
            )
        )
    } else {
        format!("PREMISE: {}", story.premise.trim())
    };
    let part_note = if total > 1 {
        format!(
            "This passage is part {} of {total} of the chapter. Cover every event in it, including its last sentence; the other parts are summarized separately.\n\n",
            part + 1
        )
    } else {
        String::new()
    };
    let earlier = earlier_summaries_context(
        earlier,
        if settings.context_limit == 0 {
            6000
        } else {
            settings.context_limit
        },
    )
    .unwrap_or_default();
    format!(
        "{SUMMARY_FRAME}\n\n{instruction}\n\nSTORY: {}\n{}\nCHAPTER: {}\n\n{earlier}{part_note}{language}\nLink names to all aliases and nicknames explicitly. Keep explicitly unresolved questions and conditions for future actions. Do not infer new questions. Condense repeated movements and background sounds first.\nPASSAGE:\n{passage}",
        story.title, memory, chapter.title,
    )
}

/// The final pass: the independently written block summaries are read as one
/// text and rewritten as one continuous summary. It is not asked to look at the
/// chapter again; every fact must already be in the combined summary. The
/// length is the author's whole-chapter target, not the per-block target.
pub fn summary_merge_prompt(combined: &str, min_words: u32, max_words: u32) -> String {
    let mut prompt = format!(
        "{SUMMARY_FRAME}\n\nEDITING TASK:\nBelow are the summaries of the consecutive blocks of one chapter, in reading order. Rewrite them as one continuous past-tense, third-person summary of that chapter — a plain record of what happens, in short factual sentences, with no imagery, atmosphere, mood or figurative language. This is an edit, not a new scene and not a review: use only the facts in the text, do not add themes, mood, interpretation or commentary, and do not invent anything. Keep every event from every block, in order; when space is tight, shorten the sentences, never drop an event. Remove repetition and seams; keep each fact, name, number, date, distance, negation, absence and open question exactly once. Start directly with the first event and end with the last unresolved fact. Preserve every nickname, alias and its link to the proper name. Use a proper name for later references — the full name or the first name the passage uses; never keep \"the woman\", \"the man\" or a similar epithet once a name is known. Do not repeat these instructions, any labels or headings, and do not pad or repeat sentences.\n\nCOMBINED BLOCK SUMMARIES:\n{}",
        combined.trim()
    );
    if max_words > 0 {
        prompt.push_str(&format!("\n\n{}", length_range_line(min_words, max_words)));
    }
    let language = summary_language(combined, false);
    let anchors = continuity_sentences(combined);
    if !anchors.is_empty() {
        prompt.push_str(&format!(
            "\n\nContinuity check (from the blocks above, in story order):\n{anchors}"
        ));
    }
    prompt.push_str(&format!("\n\nCondense repeated actions, routes and sounds first. Preserve aliases alongside real names. Preserve conditions and deadlines, including when an action is permitted. Retain only explicitly unresolved issues, and respect later resolutions. Do not copy the checklist. {language}"));
    prompt
}

pub fn lore_prompt(story: &Story, passage: &str) -> String {
    let mut out = String::new();
    out.push_str(
        "You keep the lorebook of an ongoing story. Read only the passage below and record the facts it establishes.\n\n",
    );
    out.push_str(&format!("STORY: {}\n", story.title));
    if !story.premise.trim().is_empty() {
        out.push_str(&format!("PREMISE: {}\n", story.premise.trim()));
    }
    out.push_str("\nEXISTING LOREBOOK ENTRIES:\n");
    if story.lore.is_empty() {
        out.push_str("(none yet)\n");
    } else {
        let mut entries: Vec<_> = story.lore.iter().collect();
        let hits = story.mentioned_lore(passage);
        entries.sort_by_key(|e| !hits.iter().any(|hit| hit.key == e.key));
        for entry in entries.into_iter().take(80) {
            let aliases = if entry.aliases.trim().is_empty() {
                String::new()
            } else {
                format!(" (also: {})", entry.aliases.trim())
            };
            out.push_str(&format!("- {} [{}]{}", entry.name, entry.category, aliases));
            if !entry.triggers.trim().is_empty() {
                out.push_str(&format!(" (triggers: {})", entry.triggers.trim()));
            }
            if !entry.description.trim().is_empty() {
                out.push_str(&format!(
                    ": {}",
                    trim_chars(entry.description.trim(), 260)
                ));
            }
            out.push('\n');
        }
    }
    let language = if german_prose(passage) {
        "Schreibe TEXT auf Deutsch. Übernimm für TARGET nur den Namen ohne Kategorie oder Zusätze. ALIASES enthält ausschließlich weitere Namen, mit denen der Eintrag selbst bezeichnet wird. Gegenstände, Kleidung, Eigenschaften und andere verwandte Begriffe gehören nur in TRIGGERS. Erfinde keine Begründungen für Spitznamen. Die Feldbezeichnungen bleiben englisch."
    } else {
        "Write TEXT in the language of the passage. For TARGET copy only the name without category or metadata. Only actual alternate names of the subject belong in ALIASES. Keep associated terms and attributes in TRIGGERS only."
    };
    out.push_str(&format!(
        "\nPASSAGE:\n{}\n\nTASK:\n{LORE_TASK}\n\nAnswer with exactly these label lines, filled in, and nothing else. No prose, no headings, no special tokens and no channel markers.\nTARGET: <existing entry name or NEW>\nNAME: <only for a new entry>\nCATEGORY: <Character|Place|Faction|Item|Lore>\nALIASES: <comma-separated, optional>\nTRIGGERS: <comma-separated, optional>\nTEXT: <the facts>\n\n{language}\n",
        passage.trim()
    ));
    out
}
