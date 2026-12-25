//! Version 1 records had no reading positions. Every case starts from the
//! exact bytes that the earlier browser wrote, never from today's encoder.
use super::*;
use crate::profile::storage_tests::Temporary;
use crate::site::{COLOR, GUIDE, HOME};
use Change::*;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const CHILD: &str = "OFFLINE_READER_MIGRATION_CHILD";

/// Revision 9 with recording and saving on, visits to color and home, one
/// named bookmark for the guide and two tabs.
fn version_one() -> Vec<u8> {
    let mut bytes = b"BEPR\x01".to_vec();
    bytes.extend(9_u64.to_le_bytes());
    bytes.extend([1, 1, 2, 3, 1, 1, 2, 4]);
    bytes.extend(b"Trip");
    bytes.extend([2, 2, 1]);
    let sum = bytes.iter().fold(0xcbf29ce484222325_u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    });
    bytes.extend(sum.to_le_bytes());
    bytes
}

fn write(path: &Path, bytes: &[u8]) {
    fs::write(path, bytes).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
}

fn seed(app: &Path) -> (PathBuf, PathBuf) {
    drop(Store::open(app, Mode::Normal).unwrap());
    let folder = app.join("OfflineReader");
    let records = folder.join("records");
    write(&records, &version_one());
    (records, folder.join("pending"))
}

fn check_contents(p: &Snapshot) {
    assert_eq!(p.history(), [COLOR, HOME]);
    assert_eq!(p.tabs(), [GUIDE, HOME]);
    assert_eq!(p.bookmarks()[0].key(), GUIDE);
    assert_eq!(p.bookmarks()[0].label(), "Trip");
    assert!(p.recording() && p.restoring());
}

#[test]
fn an_old_record_loads_whole_and_only_an_edit_replaces_it() {
    let root = Temporary::new();
    let (records, _) = seed(&root.0);
    let mut store = Store::open(&root.0, Mode::Normal).unwrap();
    let old = store.load().unwrap();
    check_contents(&old);
    assert_eq!(old.revision(), 9);
    assert!(
        [HOME, GUIDE, COLOR]
            .iter()
            .all(|key| old.position(key).is_none())
    );
    // Reading is not consent to write. The file keeps its version.
    assert_eq!(fs::read(&records).unwrap(), version_one());
    assert_eq!(store.edit(8, Position(HOME, 5)), Err(Error::Stale));
    assert_eq!(fs::read(&records).unwrap(), version_one());
    let new = store.edit(9, Position(HOME, 573)).unwrap();
    check_contents(&new);
    assert_eq!((new.revision(), new.position(HOME)), (10, Some(573)));
    assert_eq!(fs::read(&records).unwrap()[4], 2);
    drop(store);
    let store = Store::open(&root.0, Mode::Normal).unwrap();
    assert_eq!(store.load().unwrap(), new);
}

#[test]
fn an_interrupted_upgrade_keeps_the_old_record() {
    let root = Temporary::new();
    let (records, pending) = seed(&root.0);
    let store = Store::open(&root.0, Mode::Normal).unwrap();
    let old = store.load().unwrap();
    drop(store);
    let next = old.next(Mode::Normal, 9, Position(HOME, 573)).unwrap();
    let staged = codec::encode(&next);
    for end in [0, 5, staged.len() - 1, staged.len()] {
        write(&pending, &staged[..end]);
        let store = Store::open(&root.0, Mode::Normal).unwrap();
        assert_eq!(store.load().unwrap(), old);
        assert!(!pending.exists());
        assert_eq!(fs::read(&records).unwrap(), version_one());
    }
}

#[test]
fn a_clear_during_the_upgrade_leaves_no_visit_or_position() {
    let root = Temporary::new();
    seed(&root.0);
    let mut store = Store::open(&root.0, Mode::Normal).unwrap();
    store.edit(9, Position(COLOR, 470)).unwrap();
    let cleared = store.edit(10, ClearHistory).unwrap();
    // The place that a window saves while closing holds the older ticket.
    assert_eq!(store.edit(10, Position(COLOR, 480)), Err(Error::Stale));
    assert_eq!(store.edit(11, Position(COLOR, 480)), Err(Error::Missing));
    drop(store);
    let store = Store::open(&root.0, Mode::Normal).unwrap();
    assert_eq!(store.load().unwrap(), cleared);
    assert!(cleared.history().is_empty() && cleared.position(COLOR).is_none());
}

/// Stop a real process on either side of the rename that publishes version 2.
#[test]
fn a_process_exit_during_the_upgrade_shows_one_whole_version() {
    if let Ok(point) = std::env::var(CHILD) {
        let app = std::env::current_dir().unwrap();
        let store = Store::open(&app, Mode::Normal).unwrap();
        let next = store
            .load()
            .unwrap()
            .next(Mode::Normal, 9, Position(HOME, 573));
        let pending = store.stage(&next.unwrap()).unwrap();
        if point == "after" {
            fs::rename(pending, store.root.join("records")).unwrap();
        }
        std::process::exit(77);
    }
    for (point, revision, position) in [("before", 9, None), ("after", 10, Some(573))] {
        let root = Temporary::new();
        let (_, pending) = seed(&root.0);
        let name = "a_process_exit_during_the_upgrade_shows_one_whole_version";
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("profile::storage::migration::{name}")])
            .current_dir(&root.0)
            .env(CHILD, point)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(77));
        assert_eq!(pending.exists(), point == "before");
        let store = Store::open(&root.0, Mode::Normal).unwrap();
        let p = store.load().unwrap();
        check_contents(&p);
        assert_eq!((p.revision(), p.position(HOME)), (revision, position));
        assert!(!pending.exists());
    }
}
