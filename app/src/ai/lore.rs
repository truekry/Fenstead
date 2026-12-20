//! Lore suggestions: reading a proposal out of a reply and the offline demo proposal.

use super::*;

/// One parsed answer from the lorebook pass, resolved against the entries that
/// exist right now. `target` is Some when the facts belong to an entry.
#[derive(Clone, Debug, PartialEq)]
pub struct LoreSuggestion {
    pub target: Option<String>,
    pub target_name: String,
    pub name: String,
    pub category: String,
    pub aliases: String,
    pub triggers: String,
    pub text: String,
    /// Requested details the passage does not give (e.g. "clothes"). The
    /// assistant must name them instead of inventing them.
    pub missing: String,
    /// True when the author explicitly asked the assistant to invent this
    /// entry. Such facts are a proposal, not a record of the chapter.
    pub invented: bool,
    pub well_formed: bool,
}

/// Reads the labeled reply. Local models drift, so the parser is forgiving:
/// bold markers and list dashes are ignored, a line without a label after TEXT
/// is appended to the text, and a reply with no labels at all still becomes a
/// proposal the author can fix in the window.
pub fn parse_lore_reply(reply: &str, story: &Story) -> LoreSuggestion {
    parse_lore_reply_inner(reply, story, true)
}

/// The same shape for an invented entry. No target is resolved: invention
/// never changes canon. An existing name blocks the proposal.
pub fn parse_invented_reply(reply: &str, story: &Story) -> LoreSuggestion {
    let mut suggestion = parse_lore_reply_inner(reply, story, false);
    suggestion.target = None;
    suggestion.invented = true;
    suggestion
}

fn parse_lore_reply_inner(reply: &str, story: &Story, resolve: bool) -> LoreSuggestion {
    let clean = reply.replace("**", "").replace('`', "");
    let mut target = String::new();
    let mut name = String::new();
    let mut category = String::new();
    let mut aliases = String::new();
    let mut triggers = String::new();
    let mut text = String::new();
    let mut missing = String::new();
    let mut in_text = false;
    let mut any_field = false;
    let mut conflicting = false;

    for raw in clean.lines() {
        let line = raw
            .trim()
            .trim_start_matches(['-', '*', '•', '#', ' '])
            .trim();
        let (key, value) = match line.split_once(':') {
            Some((key, value)) => (key.trim().to_lowercase(), unquote(value)),
            None => (String::new(), String::new()),
        };
        match key.as_str() {
            "target" | "ziel" => {
                if !target.is_empty() && identity(&target) != identity(&value) {
                    conflicting = true;
                }
                target = value;
                in_text = false;
                any_field = true;
            }
            "name" => {
                if !name.is_empty() && identity(&name) != identity(&value) {
                    conflicting = true;
                }
                name = value;
                in_text = false;
                any_field = true;
            }
            "category" | "kategorie" => {
                category = value;
                in_text = false;
                any_field = true;
            }
            "aliases" | "alias" | "aliasse" | "auch bekannt als" => {
                merge_list(&mut aliases, &clean_list(&value));
                in_text = false;
                any_field = true;
            }
            "triggers" | "trigger" | "trigger words" | "triggerwörter" | "auslöser" => {
                merge_list(&mut triggers, &clean_list(&value));
                in_text = false;
                any_field = true;
            }
            "missing" | "not described" | "not_described" => {
                missing = value;
                in_text = false;
                any_field = true;
            }
            "text" | "description" | "beschreibung" | "facts" | "fakten" => {
                if !text.split("\n\n").any(|old| old.trim() == value.trim()) {
                    if !text.is_empty() {
                        text.push_str("\n\n");
                    }
                    text.push_str(&value);
                }
                in_text = true;
                any_field = true;
            }
            _ if in_text => {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(line);
            }
            _ => {}
        }
    }

    if !any_field {
        text = clean.trim().to_string();
    }
    let text = if absent(&text) {
        String::new()
    } else {
        text.trim().to_string()
    };
    let mut name = if absent(&name) {
        String::new()
    } else {
        name.trim().to_string()
    };
    let mut target_name = target.trim().to_string();
    // Models often copy the display label from the list of existing entries.
    for field in [&mut target_name, &mut name] {
        let (bare, tag) = bare_label(field);
        if let Some(tag) = tag {
            let inferred = normalize_category(tag);
            if !absent(&category) && normalize_category(&category) != inferred {
                conflicting = true;
            }
            category = inferred;
            *field = unquote(bare);
        }
    }
    let explicit = !matches!(
        identity(&target_name).as_str(),
        "" | "new" | "neu" | "none" | "n/a" | "-"
    );
    if !explicit {
        target_name.clear();
    }
    if name.is_empty() {
        name = target_name.clone();
    }
    let mut target_id = None;
    if resolve {
        let matches = candidates(story, if explicit { &target_name } else { &name });
        if let [entry] = matches.as_slice() {
            // Different full names must never be merged on a model's guess.
            let agrees = name.is_empty()
                || identity(&name) == identity(&entry.name)
                || entry
                    .aliases
                    .split([',', ';'])
                    .any(|a| identity(a) == identity(&name));
            if agrees
                && (explicit
                    || category.is_empty()
                    || normalize_category(&category) == entry.category)
            {
                target_id = Some(entry.key.clone());
                name = entry.name.clone();
                category = entry.category.clone();
            } else {
                any_field = false;
            }
        } else if matches.len() > 1 || (explicit && identity(&target_name) != identity(&name)) {
            any_field = false;
        }
    }
    if conflicting {
        target_id = None;
        name.clear();
    }
    target_name = name.clone();
    let aliases = other_names(&name, &aliases);
    let triggers = clean_list(&triggers);
    if lore_conflict(story, target_id.as_deref(), &name, &aliases) {
        any_field = false;
    }

    LoreSuggestion {
        target: target_id,
        target_name,
        name,
        category: normalize_category(&category),
        aliases: aliases.trim().to_string(),
        triggers: triggers.trim().to_string(),
        text,
        missing: missing.trim().to_string(),
        invented: false,
        well_formed: any_field && !conflicting,
    }
}

/// Write a parsed lore proposal into the story. Returns the entry name and
/// whether a new entry was created. Updates only add facts; the entry's own
/// name and category stay the truth.
pub fn apply_lore_suggestion(
    story: &mut Story,
    suggestion: &LoreSuggestion,
) -> Option<(String, bool)> {
    let facts = suggestion.text.trim();
    if !suggestion.well_formed
        || lore_conflict(
            story,
            suggestion.target.as_deref(),
            &suggestion.name,
            &suggestion.aliases,
        )
    {
        return None;
    }
    if facts.is_empty()
        && (suggestion.target.is_none()
            || (suggestion.aliases.is_empty() && suggestion.triggers.is_empty()))
    {
        return None;
    }
    if let Some(target) = suggestion.target.as_deref() {
        if let Some(entry) = story.lore.iter_mut().find(|entry| entry.key == target) {
            if identity(&entry.name) != identity(&suggestion.name) || suggestion.invented {
                return None;
            }
            merge_lore_fields(entry, facts, &suggestion.aliases, &suggestion.triggers);
            return Some((entry.name.clone(), false));
        }
        return None;
    }
    let name = suggestion.name.trim();
    if absent(name) || !name.chars().any(char::is_alphanumeric) {
        return None;
    }
    let category = match suggestion.category.trim() {
        "" => "Lore".to_string(),
        category => category.to_string(),
    };
    let number = story.next_lore.max(1);
    story.lore.push(LoreEntry {
        key: crate::model::lore_key(&story.key, number),
        name: name.to_string(),
        category,
        aliases: other_names(name, &suggestion.aliases),
        triggers: clean_list(&suggestion.triggers),
        description: facts.to_string(),
        pinned: false,
        invented: suggestion.invented,
    });
    story.next_lore = number.saturating_add(1);
    Some((name.to_string(), true))
}

/// Keep dates, initials and short abbreviations with the following text.
/// Only verbatim repeats are safe to remove from an accepted proposal.
fn lore_sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    for range in super::summarize::sentence_ranges(text) {
        let sentence = text[start..range.end].trim();
        if let Some(word) = sentence
            .split_whitespace()
            .last()
            .and_then(|w| w.strip_suffix('.'))
        {
            if word.chars().all(|c| c.is_ascii_digit())
                || word.chars().count() == 1
                || matches!(word, "Dr" | "Mr" | "Mrs" | "Prof" | "St" | "bzw" | "z.B")
            {
                continue;
            }
        }
        out.push(sentence);
        start = range.end;
    }
    if !text[start..].trim().is_empty() {
        out.push(text[start..].trim());
    }
    out
}

pub(crate) fn merge_lore_fields(entry: &mut LoreEntry, facts: &str, aliases: &str, triggers: &str) {
    let mut known: std::collections::HashSet<_> = entry
        .description
        .split("\n\n")
        .flat_map(lore_sentences)
        .collect();
    let mut additions = Vec::new();
    for paragraph in facts.split("\n\n").map(str::trim) {
        let sentences = lore_sentences(paragraph);
        let fresh: Vec<_> = sentences
            .iter()
            .copied()
            .filter(|s| known.insert(*s))
            .collect();
        if !fresh.is_empty() {
            additions.push(if fresh.len() == sentences.len() {
                paragraph.to_owned()
            } else {
                fresh.join(" ")
            });
        }
    }
    for addition in additions {
        if !entry.description.trim().is_empty() {
            entry.description.push_str("\n\n");
        }
        entry.description.push_str(&addition);
    }
    merge_list(&mut entry.aliases, &other_names(&entry.name, aliases));
    merge_list(&mut entry.triggers, &clean_list(triggers));
}

/// Add comma-separated items that are not already in the list, ignoring case
/// and stray spaces.
fn merge_list(existing: &mut String, extra: &str) {
    for item in extra.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if existing
            .split(',')
            .any(|known| identity(known) == identity(item))
        {
            continue;
        }
        if !existing.trim().is_empty() {
            existing.push_str(", ");
        }
        existing.push_str(item);
    }
}

/// Offline version of the lorebook pass: uses the first known name in the
/// selection, or proposes a new entry the author can rename.
pub fn demo_lore_reply(story: &Story, passage: &str) -> String {
    let passage = passage.trim();
    let lower = passage.to_lowercase();
    let hit = story.lore.iter().find(|entry| {
        lower.contains(&entry.name.to_lowercase())
            || entry.aliases.split(',').any(|alias| {
                let alias = alias.trim().to_lowercase();
                !alias.is_empty() && lower.contains(&alias)
            })
    });
    let sentence = passage
        .split(['.', '!', '?'])
        .next()
        .unwrap_or(passage)
        .trim();
    let fact = if sentence.is_empty() {
        "Something in this passage belongs in the lorebook.".to_string()
    } else {
        format!("{sentence}.")
    };
    match hit {
        Some(entry) => format!(
            "TARGET: {}\nNAME: {}\nCATEGORY: {}\nTEXT: {}",
            entry.name, entry.name, entry.category, fact
        ),
        None => format!(
            "TARGET: NEW\nNAME: A detail from the page\nCATEGORY: Lore\nALIASES: \nTRIGGERS: \nTEXT: {}",
            fact
        ),
    }
}

// Compare whole names only. A shared first name or trigger is not an identity.
fn bare_label(value: &str) -> (&str, Option<&str>) {
    let value = value.trim().trim_end_matches('.').trim();
    for (open, close) in [('[', ']'), ('(', ')')] {
        if let Some((name, tag)) = value.strip_suffix(close).and_then(|v| v.rsplit_once(open)) {
            let category = tag.trim();
            if !name.trim().is_empty()
                && matches!(
                    category.to_lowercase().as_str(),
                    "character"
                        | "place"
                        | "faction"
                        | "item"
                        | "lore"
                        | "figur"
                        | "charakter"
                        | "person"
                        | "ort"
                        | "fraktion"
                        | "gegenstand"
                        | "objekt"
                )
            {
                return (name.trim(), Some(category));
            }
        }
    }
    (value, None)
}

fn identity(value: &str) -> String {
    bare_label(value)
        .0
        .trim()
        .trim_matches(['"', '“', '”', '„', '«', '»'])
        .trim_end_matches('.')
        .replace(['’', '‘'], "'")
        .replace(['‐', '‑', '–', '—'], "-")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(" -", "-")
        .replace("- ", "-")
        .to_lowercase()
}

fn candidates<'a>(story: &'a Story, name: &str) -> Vec<&'a LoreEntry> {
    let key = identity(name);
    if key.is_empty() {
        return vec![];
    }
    story
        .lore
        .iter()
        .filter(|e| {
            identity(&e.name) == key || e.aliases.split([',', ';']).any(|a| identity(a) == key)
        })
        .collect()
}

fn absent(value: &str) -> bool {
    matches!(
        identity(value).as_str(),
        "" | "none"
            | "n/a"
            | "null"
            | "keine"
            | "keiner"
            | "kein"
            | "-"
            | "optional"
            | "unchanged"
            | "unverändert"
            | "only for a new entry"
            | "<only for a new entry>"
    )
}

fn other_names(name: &str, value: &str) -> String {
    clean_list(value)
        .split(", ")
        .filter(|item| identity(item) != identity(name))
        .collect::<Vec<_>>()
        .join(", ")
}

fn clean_list(value: &str) -> String {
    let mut list = String::new();
    for item in value.trim_matches(['[', ']']).split([',', ';']) {
        let item = unquote(item);
        if !absent(&item) {
            merge_list(&mut list, &item);
        }
    }
    list
}

/// A new name colliding only through a proposed alias needs human review.
/// Never infer identity from that alias alone.
pub(crate) fn lore_conflict(
    story: &Story,
    target: Option<&str>,
    name: &str,
    aliases: &str,
) -> bool {
    // A loose spelling match can stop a duplicate but never authorizes an update.
    let compact = |s: &str| {
        identity(s)
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .replace('ß', "ss")
    };
    let keys: std::collections::BTreeSet<_> = std::iter::once(name)
        .chain(aliases.split([',', ';']))
        .map(compact)
        .filter(|k| !k.is_empty())
        .collect();
    story.lore.iter().any(|entry| {
        Some(entry.key.as_str()) != target
            && std::iter::once(entry.name.as_str())
                .chain(entry.aliases.split([',', ';']))
                .any(|label| keys.contains(&compact(label)))
    })
}

pub(crate) fn normalize_category(raw: &str) -> String {
    let raw = raw.trim().trim_end_matches('.');
    for known in ["Character", "Place", "Faction", "Item", "Lore"] {
        if raw.eq_ignore_ascii_case(known) {
            return known.to_string();
        }
    }
    let lower = raw.to_lowercase();
    match lower.as_str() {
        "figur" | "person" | "charakter" => return "Character".into(),
        "ort" | "schauplatz" => return "Place".into(),
        "fraktion" | "gruppe" => return "Faction".into(),
        "gegenstand" | "objekt" => return "Item".into(),
        _ => {}
    }
    if lower.contains("char") {
        "Character".to_string()
    } else if lower.contains("place") || lower.contains("location") {
        "Place".to_string()
    } else if lower.contains("faction") || lower.contains("group") {
        "Faction".to_string()
    } else if lower.contains("item") || lower.contains("object") {
        "Item".to_string()
    } else {
        "Lore".to_string()
    }
}

pub(crate) fn unquote(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string()
}

#[cfg(test)]
mod apply_tests {
    use super::*;
    use crate::model::Library;

    fn suggestion(target: Option<String>, name: &str, text: &str, aliases: &str) -> LoreSuggestion {
        LoreSuggestion {
            target,
            target_name: name.to_string(),
            name: name.to_string(),
            category: "Character".to_string(),
            aliases: aliases.to_string(),
            triggers: "brass compass".to_string(),
            text: text.to_string(),
            missing: String::new(),
            invented: false,
            well_formed: true,
        }
    }

    #[test]
    fn an_update_only_adds_the_new_facts() {
        let mut library = Library::sample();
        let story = &mut library.stories[0];
        let mira = story
            .lore
            .iter()
            .find(|entry| entry.name == "Mira Vale")
            .expect("sample Mira")
            .clone();
        let before = mira.description.clone();
        let count = story.lore.len();
        let result = apply_lore_suggestion(
            story,
            &suggestion(
                Some(mira.key.clone()),
                "Mira Vale",
                "She keeps a brass compass on a leather cord.",
                "the cartographer",
            ),
        );
        assert_eq!(result, Some(("Mira Vale".to_string(), false)));
        let after = story
            .lore
            .iter()
            .find(|entry| entry.key == mira.key)
            .expect("still there");
        assert!(after.description.starts_with(&before));
        assert!(after.description.contains("brass compass"));
        assert_eq!(
            after.aliases.matches("the cartographer").count(),
            1,
            "an alias the entry already had must not be repeated"
        );
        assert!(after.triggers.contains("brass compass"));
        assert_eq!(story.lore.len(), count);
    }

    #[test]
    fn a_new_proposal_creates_an_entry_with_the_next_key() {
        let mut library = Library::sample();
        let story = &mut library.stories[0];
        let count = story.lore.len();
        let next = story.next_lore.max(1);
        let result = apply_lore_suggestion(
            story,
            &suggestion(None, "The Salt Widow", "A woman who counts the tides.", ""),
        );
        assert_eq!(result, Some(("The Salt Widow".to_string(), true)));
        assert_eq!(story.lore.len(), count + 1);
        assert_eq!(story.next_lore, next + 1);
        let created = story.lore.last().expect("new entry");
        assert_eq!(created.name, "The Salt Widow");
        assert_eq!(created.category, "Character");
        assert!(!created.key.is_empty());
    }

    #[test]
    fn an_invented_entry_is_stored_with_its_origin() {
        let mut library = Library::sample();
        let story = &mut library.stories[0];
        let count = story.lore.len();
        let mut proposal = suggestion(
            None,
            "Margit Hale",
            "Tim's mother, a night-shift nurse with a dry humour.",
            "",
        );
        proposal.invented = true;
        let result = apply_lore_suggestion(story, &proposal);
        assert_eq!(result, Some(("Margit Hale".to_string(), true)));
        assert_eq!(story.lore.len(), count + 1);
        let created = story.lore.last().expect("new entry");
        assert!(created.invented, "the entry must be marked as invented");
    }

    #[test]
    fn an_extracted_entry_stays_canon() {
        let mut library = Library::sample();
        let story = &mut library.stories[0];
        apply_lore_suggestion(
            story,
            &suggestion(None, "The Salt Widow", "A woman who counts the tides.", ""),
        );
        assert!(!story.lore.last().expect("new entry").invented);
    }

    #[test]
    fn an_invented_name_never_resolves_to_an_existing_entry() {
        let library = Library::sample();
        let story = &library.stories[0];
        let suggestion = parse_invented_reply(
            "TARGET: Mira Vale\nNAME: Mira Vale\nCATEGORY: Character\nTEXT: A new invented sister.",
            story,
        );
        assert!(suggestion.invented);
        assert_eq!(
            suggestion.target, None,
            "invention always creates a new entry"
        );
        assert_eq!(suggestion.name, "Mira Vale");
    }

    #[test]
    fn an_empty_proposal_changes_nothing() {
        let mut library = Library::sample();
        let story = &mut library.stories[0];
        assert_eq!(
            apply_lore_suggestion(story, &suggestion(None, "", "  ", "")),
            None
        );
        assert_eq!(
            apply_lore_suggestion(story, &suggestion(None, "Name only", "", "")),
            None
        );
    }
}

#[cfg(test)]
mod duplicate_tests {
    use super::*;
    use crate::model::Library;

    #[test]
    fn wrong_new_and_missing_target_resolve_alias_and_preserve_fields() {
        let mut library = Library::sample();
        let story = &mut library.stories[0];
        let count = story.lore.len();
        let entry = &mut story.lore[0];
        entry.name = "Jörg Weiß–West".into();
        entry.aliases = "Der Lotse".into();
        entry.triggers = "Hafen".into();
        entry.pinned = true;
        let old = entry.clone();
        for header in [
            "TARGET: NEW\nNAME: JÖRG   WEIẞ - WEST.",
            "NAME: der   LOTSE",
            "ZIEL: NEU\nNAME: „Jörg Weiß-West“",
        ] {
            let item=parse_lore_reply(&format!("{header}\nALIASES: Lotse J, lotse j, NONE\nTRIGGERS: Hafen; Tide; TIDE\nTEXT: Trägt Rot.\nTEXT: Trägt Rot."),story);
            assert_eq!(item.target.as_ref(), Some(&old.key));
            for _ in 0..2 {
                assert_eq!(
                    apply_lore_suggestion(story, &item),
                    Some((old.name.clone(), false))
                );
            }
        }
        let item = parse_lore_reply(
            "TARGET: Der Lotse\nNAME: N/A\nTRIGGERWÖRTER: Wind\nTEXT: NONE",
            story,
        );
        assert!(apply_lore_suggestion(story, &item).is_some());
        let entry = &story.lore[0];
        assert_eq!(
            entry.description,
            format!("{}\n\nTrägt Rot.", old.description)
        );
        assert_eq!(entry.aliases, "Der Lotse, Lotse J");
        assert_eq!(entry.triggers, "Hafen, Tide, Wind");
        assert!(entry.pinned);
        assert_eq!(entry.category, old.category);
        assert_eq!(story.lore.len(), count);
    }

    #[test]
    fn creation_rechecks_live_names_and_does_not_recreate_a_deleted_target() {
        let mut library = Library::sample();
        let story = &mut library.stories[0];
        let count = story.lore.len();
        let item=parse_lore_reply("ZIEL: NEU\nNAME: Nora West\nKATEGORIE: Figur\nALIASSE: Nord, nord\nAUSLÖSER: Blau, blau\nBESCHREIBUNG: Sie segelt.",story);
        assert_eq!(
            apply_lore_suggestion(story, &item),
            Some(("Nora West".into(), true))
        );
        assert_eq!(apply_lore_suggestion(story, &item), None);
        assert_eq!(story.lore.len(), count + 1);
        let entry = story.lore.last().unwrap();
        assert_eq!(
            (
                &entry.category[..],
                &entry.aliases[..],
                &entry.triggers[..],
                &entry.description[..]
            ),
            ("Character", "Nord", "Blau", "Sie segelt.")
        );
        let update = parse_lore_reply("TARGET: NEW\nNAME: Nord\nTEXT: Neu.", story);
        story.lore.pop();
        assert_eq!(apply_lore_suggestion(story, &update), None);
        assert_eq!(story.lore.len(), count);
    }

    #[test]
    fn ambiguous_alias_conflicting_records_and_invented_collisions_are_blocked() {
        let mut library = Library::sample();
        let story = &mut library.stories[0];
        story.lore[0].name = "Nora West".into();
        story.lore[1].name = "Nora Ost".into();
        for entry in &mut story.lore[..2] {
            entry.aliases = "Nora".into();
        }
        let before = serde_json::to_string(&story.lore).unwrap();
        for raw in [
            "TARGET: NEW\nNAME: Nora\nTEXT: Blau.",
            "TARGET: Nora West\nNAME: Nora Ost\nTEXT: Blau.",
            "NAME: NoraWest\nTEXT: Blau.",
            "NAME: Nora-West\nTEXT: Blau.",
            "NAME: Neuhaus\nALIASES: Nora\nTEXT: Blau.",
            "NAME: West\nTEXT: Rot.\nNAME: Ost\nTEXT: Blau.",
        ] {
            let proposal = parse_lore_reply(raw, story);
            assert_eq!(apply_lore_suggestion(story, &proposal), None);
        }
        let invented = parse_invented_reply("NAME: Nora West\nTEXT: Blau.", story);
        assert_eq!(apply_lore_suggestion(story, &invented), None);
        assert_eq!(serde_json::to_string(&story.lore).unwrap(), before);
        let different = parse_lore_reply("TARGET: NEW\nNAME: Nora Süd\nTEXT: Blau.", story);
        assert_eq!(
            apply_lore_suggestion(story, &different),
            Some(("Nora Süd".into(), true))
        );
    }
}

#[cfg(test)]
mod decorated_labels {
    use super::*;
    #[test]
    fn strip_only_known_categories_and_recheck_at_save() {
        let mut library = crate::model::Library::sample();
        let story = &mut library.stories[0];
        let count = story.lore.len();
        let entry = &mut story.lore[0];
        entry.name = "Elin Berg".into();
        entry.category = "Character".into();
        entry.aliases = "Rabe".into();
        let key = entry.key.clone();
        for header in [
            "TARGET: Elin Berg [Character]",
            "TARGET: Rabe (Figur)",
            "TARGET: NEW\nNAME: Elin Berg [Character]",
        ] {
            let item = parse_lore_reply(&format!("{header}\nTEXT: Hütet das Tor."), story);
            assert_eq!(item.target.as_ref(), Some(&key));
            assert_eq!(
                apply_lore_suggestion(story, &item),
                Some(("Elin Berg".into(), false))
            );
        }
        let mut stale = parse_lore_reply("TARGET: NEW\nNAME: Fremde\nTEXT: Neu.", story);
        stale.name = "Rabe [Character]".into();
        assert_eq!(apply_lore_suggestion(story, &stale), None);
        assert_eq!(story.lore.len(), count);
        let distinct = parse_lore_reply(
            "TARGET: NEW\nNAME: Elin Berg (die Jüngere)\nTEXT: Tochter.",
            story,
        );
        assert_eq!(distinct.name, "Elin Berg (die Jüngere)");
        assert!(distinct.target.is_none());
    }
}

#[test]
fn lore_update_keeps_new_sentences_and_distinct_dates() {
    let mut entry = crate::model::Library::sample().stories[0].lore[0].clone();
    entry.description = "Am 17. Oktober kam sie an. Ihr Mantel ist blau.".into();
    let facts = "Am 17. November ging sie fort. Ihr Mantel ist blau. Sie trägt eine Uhr.";
    for _ in 0..2 {
        merge_lore_fields(&mut entry, facts, "", "");
    }
    assert_eq!(entry.description,"Am 17. Oktober kam sie an. Ihr Mantel ist blau.\n\nAm 17. November ging sie fort. Sie trägt eine Uhr.");
}
