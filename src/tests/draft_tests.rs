//! Drafts: where they go, what survives, and what stops surviving.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::{
    dirs::{Layout, UserDir},
    draft::DraftStore,
};

/// A directory this test owns outright, removed when it drops.
struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock is after the epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("schemaui-{label}-{unique}"));
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn state_and_data_follow_the_platform_directory_layout() {
    let home = Path::new("/home/ada");
    let app_data = Path::new(r"C:\Users\Ada\AppData\Local");
    for (kind, xdg_default) in [(UserDir::State, "state"), (UserDir::Data, "share")] {
        for (layout, home, xdg, local_app_data, expected) in [
            (
                Layout::MacOs,
                Some(home),
                None,
                None,
                home.join("Library/Application Support"),
            ),
            (
                Layout::Windows,
                Some(home),
                None,
                Some(app_data),
                app_data.to_owned(),
            ),
            (
                Layout::Xdg,
                Some(home),
                None,
                None,
                home.join(".local").join(xdg_default),
            ),
            (
                Layout::Xdg,
                Some(home),
                Some(Path::new("/xdg")),
                None,
                PathBuf::from("/xdg"),
            ),
            (
                Layout::Xdg,
                None,
                Some(Path::new("/xdg")),
                None,
                PathBuf::from("/xdg"),
            ),
        ] {
            assert_eq!(
                kind.resolve_in(layout, home, xdg, local_app_data),
                Some(expected.join("schemaui"))
            );
        }
    }
}

#[test]
fn a_platform_that_offers_nowhere_gets_no_directory() {
    for layout in [Layout::Windows, Layout::MacOs, Layout::Xdg] {
        for kind in [UserDir::State, UserDir::Data] {
            assert_eq!(kind.resolve_in(layout, None, None, None), None);
        }
    }
}

#[test]
fn a_saved_draft_comes_back() {
    let dir = TempDir::new("draft-roundtrip");
    let store = DraftStore::at(dir.join("nested/session.json"));
    assert_eq!(store.load(), None, "nothing saved yet");

    let value = json!({ "name": "ada", "port": 8080 });
    store
        .save(&value)
        .expect("save should create its directory");

    assert_eq!(store.load(), Some(value));
}

#[test]
fn saving_twice_keeps_the_second_answer() {
    let dir = TempDir::new("draft-overwrite");
    let store = DraftStore::at(dir.join("session.json"));

    store.save(&json!({ "step": 1 })).expect("first save");
    store.save(&json!({ "step": 2 })).expect("second save");

    assert_eq!(store.load(), Some(json!({ "step": 2 })));
    assert!(
        std::fs::read_dir(&dir.0)
            .expect("list saved draft directory")
            .all(|entry| entry.expect("draft entry").path().extension() != Some("part".as_ref())),
        "no staging file should remain after a save"
    );
}

#[test]
fn a_discarded_draft_is_gone_and_discarding_twice_is_harmless() {
    let dir = TempDir::new("draft-discard");
    let store = DraftStore::at(dir.join("session.json"));
    store.save(&json!({ "answer": 42 })).expect("save");

    store.discard();
    assert_eq!(store.load(), None);

    // Reached whenever a session ends twice over — an exit racing a deadline,
    // say — and must not turn a finished session into a failed one.
    store.discard();
    assert_eq!(store.load(), None);
}

#[test]
fn an_unreadable_draft_is_skipped_rather_than_fatal() {
    let dir = TempDir::new("draft-corrupt");
    let path = dir.join("session.json");
    std::fs::write(&path, "{ this is not json").expect("write corrupt draft");

    // Losing a draft is bad; refusing to open the form because of one is worse.
    assert_eq!(DraftStore::at(&path).load(), None);
}

#[cfg(unix)]
#[test]
fn drafts_are_readable_only_by_their_owner() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new("draft-perms");
    let store = DraftStore::at(dir.join("session.json"));
    store
        .save(&json!({ "api_key": "s3cret" }))
        .expect("save should succeed");

    let mode = std::fs::metadata(store.path())
        .expect("draft metadata")
        .permissions()
        .mode();
    assert_eq!(
        mode & 0o777,
        0o600,
        "drafts hold whatever the user typed, passwords included"
    );
}

#[test]
fn the_same_form_resolves_to_the_same_draft_and_a_different_one_does_not() {
    let schema = json!({ "type": "object", "properties": { "port": { "type": "integer" } } });
    let reordered = json!({ "properties": { "port": { "type": "integer" } }, "type": "object" });
    let other = json!({ "type": "object", "properties": { "host": { "type": "string" } } });

    let Ok(first) = DraftStore::for_schema(&schema) else {
        // A machine with no home directory runs without drafts by design.
        return;
    };
    let second = DraftStore::for_schema(&reordered).expect("state dir resolved once already");
    let different = DraftStore::for_schema(&other).expect("state dir resolved once already");

    assert_eq!(
        first.path(),
        second.path(),
        "key order is not identity: the same form written two ways must find \
         its own draft"
    );
    assert_ne!(first.path(), different.path());
}
