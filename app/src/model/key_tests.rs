//! Story keys and the chapter/lore keys derived from them.

use super::*;
use std::collections::HashSet;

fn chapter_number(key: &str, story_key: &str) -> Option<u32> {
    key.strip_prefix(&format!("{story_key}-"))?.parse().ok()
}

fn lore_number(key: &str, story_key: &str) -> Option<u32> {
    key.strip_prefix(&format!("{story_key}-L"))?.parse().ok()
}

#[test]
fn item_keys_use_the_story_key_and_three_digit_numbers() {
    assert_eq!(chapter_key("A43K", 1), "A43K-001");
    assert_eq!(chapter_key("A43K", 12), "A43K-012");
    assert_eq!(chapter_key("A43K", 1000), "A43K-1000");
    assert_eq!(lore_key("A43K", 1), "A43K-L001");
}

#[test]
fn sample_stories_get_one_short_key_and_matching_item_keys() {
    let library = Library::sample();
    let mut story_keys = HashSet::new();
    for story in &library.stories {
        assert!(
            is_story_key(&story.key),
            "invalid story key: {:?}",
            story.key
        );
        assert!(story_keys.insert(story.key.clone()), "duplicate story key");

        let mut chapters = HashSet::new();
        for chapter in &story.chapters {
            let number = chapter_number(&chapter.key, &story.key)
                .unwrap_or_else(|| panic!("bad chapter key: {:?}", chapter.key));
            assert!(number >= 1);
            assert!(chapters.insert(chapter.key.clone()));
        }

        let mut lore = HashSet::new();
        for entry in &story.lore {
            let number = lore_number(&entry.key, &story.key)
                .unwrap_or_else(|| panic!("bad lore key: {:?}", entry.key));
            assert!(number >= 1);
            assert!(lore.insert(entry.key.clone()));
        }
    }
}

#[test]
fn a_new_key_avoids_an_existing_one_even_for_the_same_title_and_time() {
    let mut used = HashSet::new();
    let first = unique_story_key("The Lantern Coast", 1_700_000_000_000, &used);
    used.insert(first.clone());
    let second = unique_story_key("The Lantern Coast", 1_700_000_000_000, &used);
    assert!(is_story_key(&first));
    assert!(is_story_key(&second));
    assert_ne!(first, second);
}

#[test]
fn old_stories_and_items_get_keys_without_losing_their_numbers() {
    let mut library = Library::sample();
    for story in &mut library.stories {
        story.key.clear();
        story.created_at = 0;
        story.next_chapter = 1;
        story.next_lore = 1;
        for chapter in &mut story.chapters {
            chapter.key.clear();
        }
        for entry in &mut story.lore {
            entry.key.clear();
        }
    }
    ensure_library_keys(&mut library);

    for story in &library.stories {
        assert!(is_story_key(&story.key));
        let chapter_numbers: Vec<u32> = story
            .chapters
            .iter()
            .map(|chapter| chapter_number(&chapter.key, &story.key).expect("chapter key"))
            .collect();
        assert_eq!(
            chapter_numbers,
            (1..=story.chapters.len() as u32).collect::<Vec<_>>()
        );
        let lore_numbers: Vec<u32> = story
            .lore
            .iter()
            .map(|entry| lore_number(&entry.key, &story.key).expect("lore key"))
            .collect();
        assert_eq!(
            lore_numbers,
            (1..=story.lore.len() as u32).collect::<Vec<_>>()
        );
        assert_eq!(
            story.next_chapter,
            story.chapters.len() as u32 + 1,
            "the next chapter number follows the highest used one"
        );
        assert_eq!(
            story.next_lore,
            story.lore.len() as u32 + 1,
            "the next lore number follows the highest used one"
        );
    }
}

#[test]
fn a_title_change_does_not_change_an_existing_story_key() {
    let mut library = Library::sample();
    let before = library.stories[0].key.clone();
    library.stories[0].title = "A Completely Different Title".to_string();
    ensure_library_keys(&mut library);
    assert_eq!(library.stories[0].key, before);
}

#[test]
fn a_key_with_the_wrong_shape_is_replaced_and_items_follow_it() {
    let mut library = Library::sample();
    let old = library.stories[0].key.clone();
    library.stories[0].key = "bad".to_string();
    ensure_library_keys(&mut library);
    let new = &library.stories[0].key;
    assert!(is_story_key(new));
    let _ = old;
    for chapter in &library.stories[0].chapters {
        assert!(
            chapter_number(&chapter.key, new).is_some(),
            "{:?}",
            chapter.key
        );
    }
    for entry in &library.stories[0].lore {
        assert!(lore_number(&entry.key, new).is_some(), "{:?}", entry.key);
    }
}

#[test]
fn a_missing_key_does_not_take_a_later_storys_valid_key() {
    let sample = Library::sample();
    let mut first = sample.stories[0].clone();
    let mut second = sample.stories[1].clone();
    first.key = "bad".to_string();
    first.created_at = 0;
    // The key the broken story would generate on its own.
    let wanted = unique_story_key(&first.title, 0, &HashSet::new());
    second.key = wanted.clone();
    second.created_at = 5;
    for (index, chapter) in second.chapters.iter_mut().enumerate() {
        chapter.key = chapter_key(&wanted, index as u32 + 1);
    }
    for (index, entry) in second.lore.iter_mut().enumerate() {
        entry.key = lore_key(&wanted, index as u32 + 1);
    }
    second.next_chapter = second.chapters.len() as u32 + 1;
    second.next_lore = second.lore.len() as u32 + 1;
    let mut library = sample;
    library.stories = vec![first, second];

    ensure_library_keys(&mut library);
    assert_eq!(
        library.stories[1].key, wanted,
        "a valid existing key must survive filling in a missing one"
    );
    assert!(is_story_key(&library.stories[0].key));
    assert_ne!(library.stories[0].key, wanted);
    for chapter in &library.stories[1].chapters {
        assert!(chapter_number(&chapter.key, &wanted).is_some(), "{:?}", chapter.key);
    }
}

#[test]
fn a_maxed_item_number_wraps_and_never_hangs() {
    let mut story = Library::sample().stories[0].clone();
    story.key = "AAAA".to_string();
    story.chapters.truncate(2);
    story.chapters[0].key = chapter_key("AAAA", u32::MAX);
    story.chapters[1].key.clear();
    story.next_chapter = u32::MAX;
    story.lore.truncate(2);
    story.lore[0].key = lore_key("AAAA", u32::MAX);
    story.lore[1].key.clear();
    story.next_lore = u32::MAX;
    let mut library = Library::sample();
    library.stories = vec![story];

    ensure_library_keys(&mut library);
    let story = &library.stories[0];
    let chapters: HashSet<&str> = story.chapters.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(chapters.len(), 2, "both chapters keep distinct keys");
    assert_ne!(
        story.next_chapter,
        u32::MAX,
        "the next number must be free after the wrap"
    );
    assert!(!chapters.contains(chapter_key("AAAA", story.next_chapter).as_str()));
    let lore: HashSet<&str> = story.lore.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(lore.len(), 2);
    assert!(!lore.contains(lore_key("AAAA", story.next_lore).as_str()));
}

#[test]
fn a_corrupt_directory_of_max_numbers_cannot_exhaust_the_search() {
    let mut story = Library::sample().stories[0].clone();
    story.key = "AAAA".to_string();
    story.chapters.truncate(1);
    story.chapters[0].key = chapter_key("AAAA", u32::MAX);
    story.open_chapter = 0;
    story.next_chapter = u32::MAX;
    let mut library = Library::sample();
    library.stories = vec![story];

    ensure_library_keys(&mut library);
    let story = &library.stories[0];
    assert_eq!(story.chapters.len(), 1);
    assert_eq!(story.chapters[0].key, chapter_key("AAAA", u32::MAX));
    assert_ne!(story.next_chapter, u32::MAX);
}
