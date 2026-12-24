//! The short, story-scoped identifiers shown to the author.
//!
//! A story gets one four-character key (for example `A43K`). Its chapters are
//! `A43K-001`, `A43K-002`, ... and its lore entries `A43K-L001`, ... . These
//! keys are the identifiers; the old numeric ids are gone. They are internal
//! bookkeeping and are not shown in the interface.

use super::*;
use std::collections::HashSet;

/// Four characters give about one million combinations. That is far more than
/// a personal library needs, and the collision check below makes the final key
/// unique even when a hash repeats.
pub const STORY_KEY_LEN: usize = 4;

/// Crockford-style Base32 without the easily confused I, L, O and U.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub fn is_story_key(key: &str) -> bool {
    key.len() == STORY_KEY_LEN && key.bytes().all(|byte| ALPHABET.contains(&byte))
}

/// One candidate from the title/creation seed. The salt is increased when the
/// candidate is already in use.
fn story_key(title: &str, seed: u64, salt: u64) -> String {
    let input = format!("{}\u{1f}{seed}\u{1f}{salt}", title.trim());
    let mut value = content_hash(&input) & 0xF_FFFF; // 20 bits
    let mut key = String::with_capacity(STORY_KEY_LEN);
    for _ in 0..STORY_KEY_LEN {
        key.push(ALPHABET[(value & 0x1F) as usize] as char);
        value >>= 5;
    }
    key
}

/// A key that is not in `used` yet. The salt makes same-title, same-time books
/// distinct without adding another dependency.
pub fn unique_story_key(title: &str, seed: u64, used: &HashSet<String>) -> String {
    for salt in 0..100_000u64 {
        let key = story_key(title, seed, salt);
        if !used.contains(&key) {
            return key;
        }
    }
    // This library is larger than the four-character space can comfortably
    // serve. Keep looking with a different seed rather than returning a
    // duplicate.
    for extra in 1..u64::MAX {
        let key = story_key(title, seed.wrapping_add(extra), extra);
        if !used.contains(&key) {
            return key;
        }
    }
    unreachable!("the four-character key space cannot be exhausted")
}

pub fn chapter_key(story_key: &str, number: u32) -> String {
    format!("{story_key}-{number:03}")
}

pub fn lore_key(story_key: &str, number: u32) -> String {
    format!("{story_key}-L{number:03}")
}

/// Give every story, chapter and lore entry a key. Existing valid keys are
/// kept; missing or duplicated ones are filled in order. Old files therefore
/// survive the change without losing their numeric ids or their content.
pub fn ensure_library_keys(library: &mut Library) {
    // Every valid key is reserved before a missing one is filled in, so a
    // generated key can never take the key of a later story that already has
    // one (which would rename that story's file for nothing).
    let mut taken = HashSet::new();
    for story in &library.stories {
        if is_story_key(&story.key) {
            taken.insert(story.key.clone());
        }
    }
    let mut kept = HashSet::new();
    for (index, story) in library.stories.iter_mut().enumerate() {
        let old_key = story.key.clone();
        if !is_story_key(&old_key) || !kept.insert(old_key.clone()) {
            // Old stories have no creation time; their position in the file is
            // a stable seed, so a half-finished migration produces the same
            // key again.
            let seed = if story.created_at == 0 {
                index as u64
            } else {
                story.created_at
            };
            story.key = unique_story_key(&story.title, seed, &taken);
            taken.insert(story.key.clone());
        }
        if !old_key.is_empty() && old_key != story.key {
            remap_item_keys(story, &old_key);
        }
        ensure_chapter_keys(story);
        ensure_lore_keys(story);
    }
}

/// Give a restored story a fresh key when its old one is no longer free, so
/// two books never write to the same file.
pub(crate) fn rekey_story(story: &mut Story, used: &HashSet<String>) {
    let old_key = story.key.clone();
    let seed = if story.created_at == 0 {
        used.len() as u64
    } else {
        story.created_at
    };
    story.key = unique_story_key(&story.title, seed, used);
    if !old_key.is_empty() && old_key != story.key {
        remap_item_keys(story, &old_key);
    }
    ensure_chapter_keys(story);
    ensure_lore_keys(story);
}

/// A restored chapter whose key is already used gets the next free number.
pub(crate) fn rekey_chapter(story: &mut Story, chapter: &mut Chapter) {
    let key = story.key.clone();
    let mut used: HashSet<String> = story.chapters.iter().map(|c| c.key.clone()).collect();
    let start = story.next_chapter.max(1);
    let Some(number) = free_number(&used, |n| chapter_key(&key, n), start) else {
        return;
    };
    chapter.key = chapter_key(&key, number);
    used.insert(chapter.key.clone());
    story.next_chapter =
        free_number(&used, |n| chapter_key(&key, n), scroll_number(number)).unwrap_or(1);
}

/// The lore counterpart of [`rekey_chapter`].
pub(crate) fn rekey_lore(story: &mut Story, entry: &mut LoreEntry) {
    let key = story.key.clone();
    let mut used: HashSet<String> = story.lore.iter().map(|e| e.key.clone()).collect();
    let start = story.next_lore.max(1);
    let Some(number) = free_number(&used, |n| lore_key(&key, n), start) else {
        return;
    };
    entry.key = lore_key(&key, number);
    used.insert(entry.key.clone());
    story.next_lore = free_number(&used, |n| lore_key(&key, n), scroll_number(number)).unwrap_or(1);
}

fn scroll_number(number: u32) -> u32 {
    if number == u32::MAX {
        1
    } else {
        number + 1
    }
}

/// The first number from `start` on (wrapping after `u32::MAX`) whose key is
/// not in `used`. A corrupt file can name `key-4294967295`; without the wrap
/// the search would stay on that number forever.
fn free_number(used: &HashSet<String>, key: impl Fn(u32) -> String, start: u32) -> Option<u32> {
    let mut number = start.max(1);
    for _ in 0..=used.len() {
        if !used.contains(&key(number)) {
            return Some(number);
        }
        number = scroll_number(number);
    }
    None
}

fn remap_item_keys(story: &mut Story, old_key: &str) {
    for chapter in &mut story.chapters {
        if let Some(rest) = chapter.key.strip_prefix(&format!("{old_key}-")) {
            chapter.key = format!("{}-{rest}", story.key);
        }
    }
    for entry in &mut story.lore {
        if let Some(rest) = entry.key.strip_prefix(&format!("{old_key}-L")) {
            entry.key = format!("{}-L{rest}", story.key);
        }
    }
}

fn ensure_chapter_keys(story: &mut Story) {
    let key = story.key.clone();
    let prefix = format!("{key}-");
    let mut used = HashSet::new();
    let mut keep = Vec::with_capacity(story.chapters.len());
    let mut next = story.next_chapter.max(1);

    for chapter in &story.chapters {
        let number = chapter
            .key
            .strip_prefix(&prefix)
            .and_then(|rest| rest.parse::<u32>().ok())
            .filter(|number| *number >= 1);
        if let Some(number) = number {
            if used.insert(chapter.key.clone()) {
                next = next.max(number.saturating_add(1));
                keep.push(true);
                continue;
            }
        }
        keep.push(false);
    }

    for (index, chapter) in story.chapters.iter_mut().enumerate() {
        if keep[index] {
            continue;
        }
        let Some(number) = free_number(&used, |n| chapter_key(&key, n), next) else {
            continue;
        };
        chapter.key = chapter_key(&key, number);
        used.insert(chapter.key.clone());
        next = scroll_number(number);
    }
    story.next_chapter = free_number(&used, |n| chapter_key(&key, n), next).unwrap_or(next);
}

fn ensure_lore_keys(story: &mut Story) {
    let key = story.key.clone();
    let prefix = format!("{key}-L");
    let mut used = HashSet::new();
    let mut keep = Vec::with_capacity(story.lore.len());
    let mut next = story.next_lore.max(1);

    for entry in &story.lore {
        let number = entry
            .key
            .strip_prefix(&prefix)
            .and_then(|rest| rest.parse::<u32>().ok())
            .filter(|number| *number >= 1);
        if let Some(number) = number {
            if used.insert(entry.key.clone()) {
                next = next.max(number.saturating_add(1));
                keep.push(true);
                continue;
            }
        }
        keep.push(false);
    }

    for (index, entry) in story.lore.iter_mut().enumerate() {
        if keep[index] {
            continue;
        }
        let Some(number) = free_number(&used, |n| lore_key(&key, n), next) else {
            continue;
        };
        entry.key = lore_key(&key, number);
        used.insert(entry.key.clone());
        next = scroll_number(number);
    }
    story.next_lore = free_number(&used, |n| lore_key(&key, n), next).unwrap_or(next);
}

/// Milliseconds since the Unix epoch, used as the creation seed for a new
/// story key. The collision check handles two books created in the same
/// millisecond.
pub fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}
