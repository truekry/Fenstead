//! Tests for config.json, one file per book, and the old-library migration.

use super::secrets::*;
use super::*;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(1);

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "folio-store-{}-{}-{}",
        std::process::id(),
        name,
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temporary data folder");
    dir
}

fn legacy_text(library: &Library) -> String {
    serde_json::to_string_pretty(library).expect("legacy library")
}

fn migrated(name: &str) -> (PathBuf, Library, Store) {
    let dir = temp_dir(name);
    fs::write(dir.join("library.json"), legacy_text(&Library::sample())).expect("legacy file");
    let (library, store, report) = Store::open(&dir);
    assert!(report.migrated, "the old library must be converted");
    (dir, library, store)
}

#[test]
fn a_first_start_is_empty_and_writes_config_without_sample_books() {
    let dir = temp_dir("first-start");
    let (library, mut store, report) = Store::open(&dir);
    assert!(library.stories.is_empty(), "no sample books on first start");
    assert!(!report.migrated);
    store.save(&library).expect("save the empty library");
    assert!(dir.join("config.json").exists());
    assert!(dir.join("stories").is_dir());
    assert_eq!(
        fs::read_dir(dir.join("stories"))
            .expect("stories folder")
            .count(),
        0,
        "an empty library writes no book files"
    );

    let (again, _, _) = Store::open(&dir);
    assert!(again.stories.is_empty(), "the empty library stays empty");
}

#[test]
fn an_old_library_is_migrated_once_and_kept_as_backup() {
    let (dir, library, mut store) = migrated("migrate");
    assert_eq!(library.stories.len(), 2);
    assert!(library.stories.iter().all(|story| is_story_key(&story.key)));
    assert!(library.stories[0].chapters.iter().all(|chapter| chapter
        .key
        .starts_with(&format!("{}-", library.stories[0].key))));
    assert!(dir.join("config.json").exists());
    for story in &library.stories {
        assert!(dir
            .join("stories")
            .join(format!("{}.json", story.key))
            .exists());
    }
    assert!(!dir.join("library.json").exists());
    let backups: Vec<String> = fs::read_dir(&dir)
        .expect("data folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("library.json.migrated-"))
        .collect();
    assert_eq!(backups.len(), 1, "the old file is kept once");

    store.save(&library).expect("save migrated data");
    let (again, _, report) = Store::open(&dir);
    assert!(!report.migrated, "the new format is not migrated again");
    assert_eq!(again.stories.len(), 2);
    assert_eq!(again.stories[0].title, "The Lantern Coast");
}

#[test]
fn saved_files_use_keys_instead_of_numeric_ids() {
    let (dir, library, _) = migrated("keys-only");
    let story = &library.stories[0];
    let story_text = fs::read_to_string(dir.join("stories").join(format!("{}.json", story.key)))
        .expect("story file");
    assert!(story_text.contains("\"key\""), "{story_text}");
    assert!(
        !story_text.contains("\"id\""),
        "numeric id leaked: {story_text}"
    );
    let config = fs::read_to_string(dir.join("config.json")).expect("config");
    assert!(!config.contains("\"next_id\""), "{config}");
    assert!(!config.contains("\"active_story_id\""), "{config}");
    assert!(config.contains("\"active_story_key\""), "{config}");
}

#[test]
fn an_empty_old_library_stays_empty() {
    let dir = temp_dir("empty-legacy");
    fs::write(dir.join("library.json"), legacy_text(&Library::empty())).expect("empty legacy");
    let (library, _, report) = Store::open(&dir);
    assert!(report.migrated);
    assert!(library.stories.is_empty(), "no sample books are added");
}

#[test]
fn a_broken_old_library_is_backed_up_and_does_not_become_sample_books() {
    let dir = temp_dir("broken-legacy");
    fs::write(dir.join("library.json"), "{not json").expect("broken legacy");
    let (library, _, report) = Store::open(&dir);
    assert!(library.stories.is_empty());
    assert!(!report.warnings.is_empty());
    let backups: Vec<String> = fs::read_dir(&dir)
        .expect("data folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("library.json.broken-"))
        .collect();
    assert_eq!(backups.len(), 1);
}

#[test]
fn saving_writes_only_the_changed_book() {
    let (dir, mut library, mut store) = migrated("changed");
    let first = dir
        .join("stories")
        .join(format!("{}.json", library.stories[0].key));
    let second = dir
        .join("stories")
        .join(format!("{}.json", library.stories[1].key));
    let second_before = fs::read(&second).expect("second book");
    let first_before = fs::read(&first).expect("first book");

    library.stories[0].chapters[0]
        .body
        .push_str("\n\nA new paragraph.");
    store.save(&library).expect("save changed book");
    assert_ne!(
        fs::read(&first).expect("first book"),
        first_before,
        "the changed book was written"
    );
    assert_eq!(
        fs::read(&second).expect("second book"),
        second_before,
        "the untouched book was not rewritten"
    );
}

#[test]
fn a_broken_book_file_is_kept_aside_and_the_others_still_load() {
    let (dir, library, _) = migrated("broken-book");
    let broken_key = library.stories[1].key.clone();
    let broken_name = format!("{broken_key}.json");
    fs::write(dir.join("stories").join(&broken_name), "{broken").expect("broken book");
    let (loaded, mut store, report) = Store::open(&dir);
    assert_eq!(loaded.stories.len(), 1, "the healthy book still loads");
    assert!(!report.warnings.is_empty());
    let backups: Vec<String> = fs::read_dir(dir.join("stories"))
        .expect("stories folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(&format!("{broken_name}.broken-")))
        .collect();
    assert_eq!(backups.len(), 1, "the broken file is preserved");

    // A save must not invent the missing book.
    store.save(&loaded).expect("save healthy library");
    assert!(!dir.join("stories").join(&broken_name).exists());
}

#[test]
fn the_active_book_key_survives_a_restart() {
    let dir = temp_dir("active-key");
    let mut library = Library::sample();
    library.active_story = 1;
    let expected = library.stories[1].key.clone();
    fs::write(dir.join("library.json"), legacy_text(&library)).expect("legacy file");
    let (loaded, mut store, _) = Store::open(&dir);
    assert_eq!(
        loaded.stories[loaded.active_story].title,
        "The Orchard at Night"
    );
    assert_eq!(loaded.stories[loaded.active_story].key, expected);
    store.save(&loaded).expect("save");
    let (again, _, _) = Store::open(&dir);
    assert_eq!(again.stories[again.active_story].key, expected);
}

#[test]
fn the_chosen_look_survives_a_restart() {
    let dir = temp_dir("look");
    let mut library = Library::sample();
    library.look = crate::theme::Look::Corpo;
    fs::write(dir.join("library.json"), legacy_text(&library)).expect("legacy file");
    let (loaded, mut store, _) = Store::open(&dir);
    assert_eq!(loaded.look, crate::theme::Look::Corpo);
    store.save(&loaded).expect("save");
    let (again, _, _) = Store::open(&dir);
    assert_eq!(again.look, crate::theme::Look::Corpo);
}

#[test]
fn deleting_a_book_removes_its_file_and_undo_writes_it_back() {
    let (dir, mut library, mut store) = migrated("delete");
    let key = library.stories[0].key.clone();
    let file = dir.join("stories").join(format!("{key}.json"));
    let removed = library.delete_story(&key).expect("delete story");
    store.save(&library).expect("save after delete");
    assert!(!file.exists());

    library.insert_story(0, removed);
    store.save(&library).expect("save after undo");
    assert!(file.exists());
    let (again, _, _) = Store::open(&dir);
    assert_eq!(again.stories.len(), 2);
}

#[test]
fn a_file_dropped_after_open_is_not_removed_by_a_save() {
    let (dir, library, mut store) = migrated("foreign-file");
    let foreign = dir.join("stories").join("FOREIGN.json");
    fs::write(&foreign, "{not one of ours").expect("foreign book");

    store
        .save(&library)
        .expect("save with a foreign file present");

    assert!(
        foreign.exists(),
        "a file we never loaded must stay untouched"
    );
}

#[test]
fn books_without_a_config_still_load_and_get_one_on_save() {
    let dir = temp_dir("stories-only");
    fs::create_dir_all(dir.join("stories")).expect("stories folder");
    fs::write(
        dir.join("stories").join("7.json"),
        serde_json::to_string_pretty(&Library::sample().stories[0]).expect("story"),
    )
    .expect("story file");
    let (library, mut store, report) = Store::open(&dir);
    assert_eq!(library.stories.len(), 1);
    assert!(!report.warnings.is_empty());
    store.save(&library).expect("save");
    assert!(dir.join("config.json").exists());
}

#[test]
fn a_broken_config_keeps_story_files_and_uses_defaults() {
    let (dir, library, _) = migrated("broken-config");
    fs::write(dir.join("config.json"), "{not json").expect("broken config");
    let (loaded, mut store, report) = Store::open(&dir);
    assert_eq!(loaded.stories.len(), library.stories.len());
    assert!(!report.warnings.is_empty());
    assert!(fs::read_dir(&dir)
        .expect("data folder")
        .flatten()
        .any(|entry| entry
            .file_name()
            .to_string_lossy()
            .starts_with("config.json.broken-")));
    store.save(&loaded).expect("write a fresh config");
    assert!(dir.join("config.json").exists());
}

/// An editor on Windows may save JSON with a byte-order mark. The file must
/// load unchanged; Folio must not treat it as broken or rename it.
#[test]
fn a_config_with_a_utf8_bom_loads_without_a_backup() {
    let (dir, library, _) = migrated("bom-config");
    let text = fs::read_to_string(dir.join("config.json")).expect("config");
    fs::write(dir.join("config.json"), format!("\u{feff}{text}")).expect("write a BOM config");

    let (loaded, _store, report) = Store::open(&dir);
    assert!(
        !report
            .warnings
            .iter()
            .any(|warning| warning.contains("config.json")),
        "{:?}",
        report.warnings
    );
    assert_eq!(loaded.stories.len(), library.stories.len());
    assert!(
        !fs::read_dir(&dir)
            .expect("data folder")
            .flatten()
            .any(|entry| entry.file_name().to_string_lossy().contains(".broken-")),
        "a BOM is not a defect"
    );

    // The books are read the same way.
    let story_path = fs::read_dir(dir.join("stories"))
        .expect("stories")
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
        .expect("a book file");
    let story_text = fs::read_to_string(&story_path).expect("book");
    fs::write(&story_path, format!("\u{feff}{story_text}")).expect("write a BOM book");
    let (loaded, _, report) = Store::open(&dir);
    assert_eq!(loaded.stories.len(), library.stories.len());
    assert!(
        !report
            .warnings
            .iter()
            .any(|warning| warning.contains("book file")),
        "{:?}",
        report.warnings
    );
}

#[test]
fn an_atomic_save_leaves_no_temporary_file() {
    let (dir, library, mut store) = migrated("atomic");
    store.save(&library).expect("save");
    let leftovers: Vec<String> = fs::read_dir(&dir)
        .expect("data folder")
        .flatten()
        .chain(
            fs::read_dir(dir.join("stories"))
                .expect("stories")
                .flatten(),
        )
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "temporary files left: {leftovers:?}");
}

#[test]
fn the_key_is_sealed_and_everything_else_stays_readable() {
    let dir = temp_dir("sealed-key");
    let (mut library, mut store, _) = Store::open(&dir);
    library.settings.base_url = "http://localhost:1234/v1".to_string();
    library.settings.model = "local-model".to_string();
    library.settings.api_key = "sk-live-key".to_string();
    store.save(&library).expect("save");

    let text = fs::read_to_string(dir.join("config.json")).expect("config.json");
    assert!(
        !text.contains("sk-live-key"),
        "the plain key must not reach the file: {text}"
    );
    assert!(text.contains("api_key_sealed"), "{text}");
    assert!(text.contains("v1:"), "{text}");
    // Everything else the author may want to read or edit stays plain.
    assert!(
        text.contains("\"base_url\": \"http://localhost:1234/v1\""),
        "{text}"
    );
    assert!(text.contains("\"model\": \"local-model\""), "{text}");
    assert!(text.contains("\"look\""), "{text}");

    let (again, _, report) = Store::open(&dir);
    assert_eq!(
        again.settings.api_key, "sk-live-key",
        "the next start reads the key back"
    );
    assert!(
        !report.warnings.iter().any(|warning| warning == UNREADABLE),
        "{:?}",
        report.warnings
    );
}

#[test]
fn a_plain_key_in_an_old_config_is_sealed_at_once() {
    let dir = temp_dir("plain-key");
    let config = serde_json::json!({
        "version": 1,
        "settings": {
            "base_url": "https://api.openai.com/v1",
            "api_key": "sk-old-plain",
            "model": "gpt-4o-mini"
        },
        "look": "paper"
    });
    fs::write(
        dir.join("config.json"),
        serde_json::to_string_pretty(&config).expect("config text"),
    )
    .expect("write an old config");

    let (library, _, report) = Store::open(&dir);
    assert_eq!(
        library.settings.api_key, "sk-old-plain",
        "the key still works in this session"
    );
    let text = fs::read_to_string(dir.join("config.json")).expect("config.json");
    assert!(
        !text.contains("sk-old-plain"),
        "the plain key must be gone after the first start: {text}"
    );
    assert!(text.contains("api_key_sealed"), "{text}");
    assert!(
        report
            .warnings
            .iter()
            .all(|warning| !warning.contains("sk-old-plain")),
        "a warning must never quote the key: {:?}",
        report.warnings
    );
}

#[test]
fn a_seal_this_machine_cannot_read_starts_empty_with_a_notice() {
    let source = temp_dir("foreign-seal-source");
    let target = temp_dir("foreign-seal-target");
    // Sealed for another machine, and the target folder has no pepper either.
    let sealed = seal_with(
        &source,
        "sk-elsewhere",
        &Material {
            machine: "another-machine".to_string(),
            user: "someone".to_string(),
        },
    )
    .expect("seal");
    let config = serde_json::json!({
        "version": 1,
        "settings": {
            "base_url": "https://api.openai.com/v1",
            "api_key_sealed": sealed
        }
    });
    fs::write(
        target.join("config.json"),
        serde_json::to_string_pretty(&config).expect("config text"),
    )
    .expect("write the config");

    let (library, mut store, report) = Store::open(&target);
    assert!(
        library.settings.api_key.is_empty(),
        "an unreadable key must not be guessed"
    );
    assert!(
        report.warnings.iter().any(|warning| warning == UNREADABLE),
        "{:?}",
        report.warnings
    );

    // Saving must not destroy a seal this machine simply cannot open.
    store.save(&library).expect("save");
    let text = fs::read_to_string(target.join("config.json")).expect("config.json");
    assert!(text.contains("api_key_sealed"), "{text}");
    assert!(text.contains("v1:"), "{text}");
    assert!(!text.contains("sk-elsewhere"), "{text}");
}

#[test]
fn a_new_data_folder_takes_the_old_folio_folder_with_it() {
    let base = temp_dir("rename");
    let old = base.join("Folio");
    let new = base.join("Fenstead");
    fs::create_dir_all(&old).expect("old folder");
    fs::write(old.join("config.json"), "{}").expect("old config");

    let chosen = super::store::migrate_from_folio(&new);
    assert_eq!(chosen, new, "the new folder is used after the move");
    assert!(new.join("config.json").is_file(), "the data moved");
    assert!(!old.exists(), "the old folder is gone, not copied");
    let _ = fs::remove_dir_all(&base);
}

fn write_book_file(dir: &Path, file_name: &str, story: &Story) {
    fs::create_dir_all(dir.join("stories")).expect("stories folder");
    fs::write(
        dir.join("stories").join(file_name),
        serde_json::to_string_pretty(story).expect("story text"),
    )
    .expect("book file");
}

#[test]
fn an_old_named_book_file_is_replaced_by_its_key_without_duplicating() {
    let dir = temp_dir("old-name-edit");
    let mut story = Library::sample().stories[0].clone();
    let key = story.key.clone();
    write_book_file(&dir, "7.json", &story);

    let (mut library, mut store, _) = Store::open(&dir);
    assert_eq!(library.stories.len(), 1);
    story.chapters[0].body.push_str("\n\nA new line.");
    library.stories[0].chapters[0].body = story.chapters[0].body.clone();
    store.save(&library).expect("save the edited book");

    assert!(dir.join("stories").join(format!("{key}.json")).is_file());
    assert!(
        !dir.join("stories").join("7.json").exists(),
        "the old numeric file must be replaced by the keyed file"
    );
    let (again, _, _) = Store::open(&dir);
    assert_eq!(again.stories.len(), 1, "the book must not appear twice");
    assert_eq!(again.stories[0].chapters[0].body, library.stories[0].chapters[0].body);
}

#[test]
fn deleting_a_book_loaded_from_an_old_file_removes_that_file() {
    let dir = temp_dir("old-name-delete");
    let story = Library::sample().stories[0].clone();
    write_book_file(&dir, "7.json", &story);

    let (mut library, mut store, _) = Store::open(&dir);
    library.delete_story(&story.key).expect("delete story");
    store.save(&library).expect("save after delete");

    assert!(
        !dir.join("stories").join("7.json").exists(),
        "a deleted book must not come back from its old file"
    );
    let (again, _, _) = Store::open(&dir);
    assert!(again.stories.is_empty());
}

#[test]
fn duplicate_keys_in_memory_cannot_overwrite_the_saved_book() {
    let dir = temp_dir("duplicate-save");
    let original = Library::sample().stories[0].clone();
    write_book_file(&dir, &format!("{}.json", original.key), &original);
    let (mut library, mut store, _) = Store::open(&dir);
    library.stories[0].title.push_str(" edited");
    let mut other = original.clone();
    other.title.push_str(" duplicate");
    library.stories.push(other);
    assert!(store.save(&library).is_err());
    assert_eq!(Store::open(&dir).0.stories[0].title, original.title);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn duplicate_book_files_do_not_bring_back_a_second_copy() {
    let dir = temp_dir("duplicate-key");
    let mut first = Library::sample().stories[0].clone();
    first.key = "AAAA".to_string();
    first.created_at = 1;
    let mut second = first.clone();
    second.title = "A Second Copy".to_string();
    second.chapters[0].body.push_str(" Second copy text.");
    write_book_file(&dir, "AAAA.json", &first);
    write_book_file(&dir, "BBBB.json", &second);

    let (library, mut store, _) = Store::open(&dir);
    assert_eq!(library.stories.len(), 2);
    assert_eq!(library.stories[0].key, "AAAA", "the canonical file keeps its key");
    assert_ne!(library.stories[1].key, "AAAA");
    let second_key = library.stories[1].key.clone();
    store.save(&library).expect("save both books");

    assert!(!dir.join("stories").join("BBBB.json").exists());
    assert!(dir.join("stories").join(format!("{second_key}.json")).is_file());
    let (again, _, _) = Store::open(&dir);
    assert_eq!(again.stories.len(), 2, "no third copy after reopening");
    assert_eq!(again.stories[0].chapters[0].body, library.stories[0].chapters[0].body);
    assert_eq!(again.stories[1].chapters[0].body, library.stories[1].chapters[0].body);
}

#[test]
fn a_failed_book_write_keeps_the_old_named_file() {
    let dir = temp_dir("failed-write");
    let story = Library::sample().stories[0].clone();
    let key = story.key.clone();
    write_book_file(&dir, "7.json", &story);

    let (mut library, mut store, _) = Store::open(&dir);
    // A directory where the keyed book file belongs makes the write fail.
    fs::create_dir(dir.join("stories").join(format!("{key}.json"))).expect("blocking folder");
    library.stories[0].chapters[0].body.push_str("\n\nEdited.");
    assert!(store.save(&library).is_err());
    assert!(
        dir.join("stories").join("7.json").is_file(),
        "the only copy of the book must survive a failed save"
    );
}

#[test]
fn an_unreadable_config_is_kept_as_a_backup_and_the_books_still_load() {
    let (dir, library, _) = migrated("invalid-config");
    fs::write(dir.join("config.json"), [0xff, 0xfe, 0x00, 0x80]).expect("invalid utf-8 config");

    let (loaded, mut store, report) = Store::open(&dir);
    assert_eq!(loaded.stories.len(), library.stories.len());
    assert!(report.warnings.iter().any(|w| w.contains("config.json")), "{:?}", report.warnings);
    let backups = fs::read_dir(&dir)
        .expect("data folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("config.json.broken-"))
        .count();
    assert_eq!(backups, 1, "an unreadable config must be kept before it is replaced");
    store.save(&loaded).expect("write a fresh config");
    assert!(dir.join("config.json").is_file());
}

#[cfg(windows)]
#[test]
fn a_locked_unreadable_config_is_kept_before_a_later_save_replaces_it() {
    use std::os::windows::fs::OpenOptionsExt;
    let (dir, library, _) = migrated("locked-config");
    let holder = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(dir.join("config.json"))
        .expect("lock config.json");

    let (loaded, mut store, report) = Store::open(&dir);
    assert_eq!(loaded.stories.len(), library.stories.len());
    assert!(!report.warnings.is_empty());
    // While the file is locked, a save must not write over it.
    assert!(store.save(&loaded).is_err());
    drop(holder);

    store.save(&loaded).expect("save once the lock is gone");
    let backups = fs::read_dir(&dir)
        .expect("data folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("config.json.broken-"))
        .count();
    assert_eq!(backups, 1, "the unreadable config must be kept before it is replaced");
    assert!(dir.join("config.json").is_file());
}

#[test]
fn a_plain_key_is_sealed_even_when_an_old_seal_is_present() {
    let dir = temp_dir("plain-with-seal");
    let source = temp_dir("plain-with-seal-source");
    let foreign = seal_with(
        &source,
        "sk-other",
        &Material {
            machine: "another-machine".to_string(),
            user: "someone".to_string(),
        },
    )
    .expect("seal");
    let config = serde_json::json!({
        "version": 1,
        "settings": {
            "api_key": "sk-plain-new",
            "api_key_sealed": foreign
        }
    });
    fs::write(
        dir.join("config.json"),
        serde_json::to_string_pretty(&config).expect("config text"),
    )
    .expect("write the config");

    let (library, _, _) = Store::open(&dir);
    assert_eq!(library.settings.api_key, "sk-plain-new");
    let text = fs::read_to_string(dir.join("config.json")).expect("config.json");
    assert!(
        !text.contains("sk-plain-new"),
        "the plain key must be gone after the first start: {text}"
    );
    assert!(text.contains("api_key_sealed"), "{text}");

    let (again, _, report) = Store::open(&dir);
    assert_eq!(again.settings.api_key, "sk-plain-new", "the new seal opens on this machine");
    assert!(!report.warnings.iter().any(|w| w == UNREADABLE), "{:?}", report.warnings);
}

#[test]
fn an_unreadable_seal_keeps_the_configured_endpoint_and_model() {
    let source = temp_dir("keep-endpoint-source");
    let target = temp_dir("keep-endpoint-target");
    let sealed = seal_with(
        &source,
        "sk-elsewhere",
        &Material {
            machine: "another-machine".to_string(),
            user: "someone".to_string(),
        },
    )
    .expect("seal");
    let config = serde_json::json!({
        "version": 1,
        "settings": {
            "base_url": "https://api.openai.com/v1",
            "model": "gpt-4o-mini",
            "context_limit": 8192,
            "api_key_sealed": sealed
        }
    });
    fs::write(
        target.join("config.json"),
        serde_json::to_string_pretty(&config).expect("config text"),
    )
    .expect("write the config");

    let (library, mut store, report) = Store::open(&target);
    assert!(report.warnings.iter().any(|w| w == UNREADABLE), "{:?}", report.warnings);
    store.save(&library).expect("save");
    let text = fs::read_to_string(target.join("config.json")).expect("config.json");
    assert!(text.contains("https://api.openai.com/v1"), "{text}");
    assert!(text.contains("gpt-4o-mini"), "{text}");
    assert!(text.contains("\"context_limit\": 8192"), "{text}");
}

#[test]
fn an_unchanged_key_does_not_rewrite_the_config_on_every_save() {
    let dir = temp_dir("stable-seal");
    let (mut library, mut store, _) = Store::open(&dir);
    library.settings.api_key = "sk-keep-key".to_string();
    store.save(&library).expect("first save");
    let first = fs::read(dir.join("config.json")).expect("config.json");
    store.save(&library).expect("second save");
    let second = fs::read(dir.join("config.json")).expect("config.json");
    assert_eq!(
        first, second,
        "an unchanged key must not seal a fresh nonce and rewrite config.json"
    );
    let (again, _, _) = Store::open(&dir);
    assert_eq!(again.settings.api_key, "sk-keep-key");
}

#[test]
fn a_story_with_an_invalid_key_is_not_written_outside_the_stories_folder() {
    let dir = temp_dir("invalid-key");
    let escape_name = format!("folio-escape-{}-{}", std::process::id(), timestamp_for_test());
    let outside = dir.parent().expect("parent").join(&escape_name);
    let _ = fs::remove_file(&outside);

    let (mut library, mut store, _) = Store::open(&dir);
    let mut story = Library::sample().stories[0].clone();
    story.key = format!("../../{escape_name}");
    library.stories.push(story);
    assert!(store.save(&library).is_err(), "an invalid key must be refused");
    assert!(!outside.exists(), "nothing may be written outside stories\\");
}

fn timestamp_for_test() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0)
}
