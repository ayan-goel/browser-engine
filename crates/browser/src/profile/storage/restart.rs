use super::*;
use crate::profile::{Change, storage_tests::Temporary};
use crate::site::{COLOR, GUIDE, HOME};
use std::process::Command;

const CHILD: &str = "OFFLINE_READER_PROFILE_TEST_CHILD";
const MARKER: &str = "private-fixture-marker";
const BEFORE_RENAME: i32 = 77;

#[test]
fn exit_after_sync_keeps_the_cleared_snapshot() {
    if std::env::var_os(CHILD).is_some() {
        write_then_exit();
    }

    let root = Temporary::new();
    // Run only this test in the child. Use an empty directory, not a path
    // supplied by a command-line switch to the browser.
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "profile::storage::restart::exit_after_sync_keeps_the_cleared_snapshot",
            "--nocapture",
        ])
        .current_dir(&root.0)
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(BEFORE_RENAME));
    for stream in [output.stdout, output.stderr] {
        assert!(!String::from_utf8_lossy(&stream).contains(MARKER));
    }

    let app = root.0.join("synthetic-app");
    let folder = app.join("OfflineReader");
    let pending = folder.join("pending");
    let staged = codec::decode(&fs::read(&pending).unwrap()).unwrap();
    assert_eq!(staged.history(), [COLOR]);
    let records = folder.join("records");
    let committed = fs::read(&records).unwrap();
    assert!(!String::from_utf8_lossy(&committed).contains(MARKER));
    // The child skipped normal destructor cleanup. The directory lock must
    // be available and a complete but unpublished candidate must disappear.
    let mut store = Store::open(&app, Mode::Normal).unwrap();
    let p = store.load().unwrap();
    assert!(p.history().is_empty() && p.tabs().is_empty());
    assert_eq!(p.bookmarks()[0].key(), GUIDE);
    assert_eq!(p.bookmarks()[0].label(), "");
    assert_eq!(p.bookmarks().len(), 1);
    assert!(!pending.exists());
    assert_eq!(
        store.edit(p.revision() - 1, Change::Visit(HOME)),
        Err(Error::Stale)
    );
    assert_eq!(fs::read(&records).unwrap(), committed);
    store.edit(p.revision(), Change::Visit(GUIDE)).unwrap();
}

fn write_then_exit() -> ! {
    // Exclusive creation prevents a misconfigured test from adopting any
    // existing folder. Only the parent owns cleanup after abrupt exit.
    let app = std::env::current_dir().unwrap().join("synthetic-app");
    fs::DirBuilder::new().mode(0o700).create(&app).unwrap();
    let mut store = Store::open(&app, Mode::Normal).unwrap();
    let mut snapshot = Snapshot::default();
    for edit in [
        Change::RecordHistory(true),
        Change::Visit(HOME),
        Change::ConfirmBookmark(GUIDE),
        Change::Restore(true),
        Change::SaveTabs(&[HOME, GUIDE]),
        Change::ClearHistory,
    ] {
        snapshot = store.edit(snapshot.revision(), edit).unwrap();
    }
    assert_eq!(
        snapshot.next(
            Mode::Private,
            snapshot.revision(),
            Change::Rename(GUIDE, MARKER)
        ),
        Err(Error::Private)
    );
    let candidate = snapshot
        .next(Mode::Normal, snapshot.revision(), Change::Visit(COLOR))
        .unwrap();
    store.stage(&candidate).unwrap();
    // Exit after the production file sync and before the rename, avoiding
    // sleeps, races and any failpoint exposed to a normal browser build.
    std::process::exit(BEFORE_RENAME)
}
