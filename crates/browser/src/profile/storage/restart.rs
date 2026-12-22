use super::*;
use crate::profile::{Change, storage_tests::Temporary};
use crate::site::{COLOR, GUIDE, HOME};
use std::process::Command;

const CHILD: &str = "OFFLINE_READER_PROFILE_TEST_CHILD";
const MARKER: &str = "private-fixture-marker";
#[derive(Clone, Copy, PartialEq, Eq)]
enum ExitPoint {
    BeforeRename = 77,
    AfterRename = 78,
}

#[test]
fn exit_after_sync_keeps_the_cleared_snapshot() {
    check_restart(
        "exit_after_sync_keeps_the_cleared_snapshot",
        ExitPoint::BeforeRename,
    );
}

#[test]
fn exit_after_rename_exposes_the_clear_before_directory_sync() {
    check_restart(
        "exit_after_rename_exposes_the_clear_before_directory_sync",
        ExitPoint::AfterRename,
    );
}

fn check_restart(test: &str, point: ExitPoint) {
    if std::env::var_os(CHILD).is_some() {
        write_then_exit(point);
    }

    let root = Temporary::new();
    // Run only this test in the child. Use an empty directory, not a path
    // supplied by a command-line switch to the browser.
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            &format!("profile::storage::restart::{test}"),
            "--nocapture",
        ])
        .current_dir(&root.0)
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(point as i32));
    for stream in [output.stdout, output.stderr] {
        assert!(!String::from_utf8_lossy(&stream).contains(MARKER));
    }

    let app = root.0.join("synthetic-app");
    let folder = app.join("OfflineReader");
    let pending = folder.join("pending");
    if point == ExitPoint::BeforeRename {
        let staged = codec::decode(&fs::read(&pending).unwrap()).unwrap();
        assert_eq!(staged.history(), [COLOR]);
    } else {
        assert!(!pending.exists());
    }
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

fn write_then_exit(point: ExitPoint) -> ! {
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
    let cleared = snapshot
        .next(Mode::Normal, snapshot.revision(), Change::ClearHistory)
        .unwrap();
    match point {
        ExitPoint::BeforeRename => {
            let committed = store
                .edit(snapshot.revision(), Change::ClearHistory)
                .unwrap();
            assert_eq!(committed, cleared);
            let candidate = cleared
                .next(Mode::Normal, cleared.revision(), Change::Visit(COLOR))
                .unwrap();
            store.stage(&candidate).unwrap();
        }
        ExitPoint::AfterRename => {
            // Reproduce the commit point without a production failpoint.
            // Process exit tests visibility, not survival of a power cut.
            let pending = store.stage(&cleared).unwrap();
            fs::rename(pending, store.root.join("records")).unwrap();
        }
    }
    std::process::exit(point as i32)
}

#[test]
fn failed_directory_sync_reports_uncertainty_and_requires_reload() {
    use std::os::fd::OwnedFd;

    let root = Temporary::new();
    let mut store = Store::open(&root.0, Mode::Normal).unwrap();
    store.edit(0, Change::Restore(true)).unwrap();
    let prior = store.edit(1, Change::SaveTabs(&[HOME, GUIDE])).unwrap();

    // Keep the real lock held while substituting a descriptor that cannot
    // sync. This exercises the error after a real file sync and rename.
    let (reader, _writer) = std::io::pipe().unwrap();
    let _lock = std::mem::replace(&mut store.directory, File::from(OwnedFd::from(reader)));
    assert_eq!(
        store.edit(prior.revision(), Change::ClearHistory),
        Err(Error::DurabilityUnknown)
    );
    let current = store.load().unwrap();
    assert_eq!(current.revision(), prior.revision() + 1);
    assert!(current.tabs().is_empty());
    assert_eq!(
        store.edit(prior.revision(), Change::SaveTabs(&[GUIDE])),
        Err(Error::Stale)
    );
    assert_eq!(store.load().unwrap(), current);
}

#[test]
fn a_duplicate_descriptor_cannot_extend_the_writers_lifetime() {
    let root = Temporary::new();
    let writer = Store::open(&root.0, Mode::Normal).unwrap();
    // A concurrent process launch can hold the same open file description
    // until exec. A duplicate makes that overlap deterministic without sleeps.
    let inherited = writer.directory.try_clone().unwrap();
    let open = || Store::open(&root.0, Mode::Normal);
    assert!(matches!(open(), Err(Error::Busy)));
    drop(writer);
    let next = open().unwrap();
    drop(inherited);
    assert!(matches!(open(), Err(Error::Busy)));
    drop(next);
    assert!(open().is_ok());
}
