use super::{Change::*, Error, Mode::*, Snapshot, Store, codec};
use crate::site::{COLOR, GUIDE, HOME};
use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt, symlink};
use std::path::PathBuf;

pub(super) struct Temporary(pub PathBuf);

impl Temporary {
    pub fn new() -> Self {
        // Refuse an existing path. Only the successful creator can clean it up.
        let root = std::env::temp_dir().join(format!(
            "offline-profile-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        Self(root)
    }

    fn folder(&self) -> PathBuf {
        self.0.join("OfflineReader")
    }

    fn file(&self) -> PathBuf {
        self.folder().join("records")
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn reject_private_before_creating_or_reading_any_files() {
    let root = Temporary::new();
    assert!(matches!(Store::open(&root.0, Private), Err(Error::Private)));
    assert!(!root.folder().exists());
    let store = Store::open(&root.0, Normal).unwrap();
    assert_eq!(store.load().unwrap(), Snapshot::default());
    assert!(!root.file().exists());
    assert!(matches!(Store::open(&root.0, Private), Err(Error::Private)));
}

#[test]
fn round_trip_atomic_clear_and_late_save_after_reopen() {
    let root = Temporary::new();
    let mut store = Store::open(&root.0, Normal).unwrap();
    assert!(matches!(Store::open(&root.0, Normal), Err(Error::Busy)));
    let mut p = Snapshot::default();
    for cmd in [
        RecordHistory(true),
        Visit(HOME),
        Visit(COLOR),
        Restore(true),
        SaveTabs(&[GUIDE, COLOR, GUIDE]),
        ConfirmBookmark(GUIDE),
        Rename(GUIDE, "Café"),
    ] {
        p = store.edit(p.revision(), cmd).unwrap();
    }
    assert_eq!(
        fs::metadata(root.file()).unwrap().permissions().mode() & 0o777,
        0o600
    );
    drop(store);
    let mut store = Store::open(&root.0, Normal).unwrap();
    assert_eq!(store.load().unwrap(), p);
    let cleared = store.edit(p.revision(), ClearHistory).unwrap();
    assert_eq!(store.edit(p.revision(), Visit(COLOR)), Err(Error::Stale));
    assert_eq!(
        store.edit(p.revision(), SaveTabs(&[HOME])),
        Err(Error::Stale)
    );
    drop(store);
    let reopened = Store::open(&root.0, Normal).unwrap().load().unwrap();
    assert_eq!(reopened, cleared);
    assert!(reopened.history().is_empty() && reopened.tabs().is_empty());
    assert_eq!(reopened.bookmarks()[0].label(), "Café");
    assert_eq!(fs::read_dir(root.folder()).unwrap().count(), 1);
}

#[test]
fn interrupted_stage_is_never_replayed_even_when_complete() {
    let root = Temporary::new();
    let mut store = Store::open(&root.0, Normal).unwrap();
    let p = store.edit(0, RecordHistory(true)).unwrap();
    let pending = p.next(Normal, 1, Visit(COLOR)).unwrap();
    drop(store);
    let stage = root.folder().join("pending");
    let bytes = codec::encode(&pending);
    for end in [0, 5, bytes.len()] {
        fs::write(&stage, &bytes[..end]).unwrap();
        fs::set_permissions(&stage, fs::Permissions::from_mode(0o600)).unwrap();
        let store = Store::open(&root.0, Normal).unwrap();
        assert_eq!(store.load().unwrap(), p);
        assert!(!stage.exists());
    }
}

#[test]
fn damaged_newer_and_oversize_files_block_updates_without_modification() {
    let root = Temporary::new();
    let mut store = Store::open(&root.0, Normal).unwrap();
    let p = store.edit(0, RecordHistory(true)).unwrap();
    let mut newer = codec::encode(&p);
    newer[4] += 1;
    let mut broken = codec::encode(&p);
    broken[5] ^= 1;
    for (data, err) in [
        (newer, Error::Version),
        (broken, Error::Damaged),
        (vec![], Error::Damaged),
        (vec![0; 255], Error::Damaged),
        (vec![0; 256], Error::Damaged),
        (vec![0; 257], Error::Limit),
    ] {
        fs::write(root.file(), &data).unwrap();
        assert_eq!(store.edit(1, ClearHistory), Err(err));
        assert_eq!(fs::read(root.file()).unwrap(), data);
    }
}

#[test]
fn reject_shared_paths_and_unsafe_links() {
    let root = Temporary::new();
    let alias = root.0.join("alias");
    symlink(&root.0, &alias).unwrap();
    assert!(matches!(
        Store::open(&alias, Normal),
        Err(Error::UnsafePath)
    ));
    symlink(&root.0, root.folder()).unwrap();
    assert!(matches!(
        Store::open(&root.0, Normal),
        Err(Error::UnsafePath)
    ));
    fs::remove_file(root.folder()).unwrap();
    let mut store = Store::open(&root.0, Normal).unwrap();
    let p = store.edit(0, ConfirmBookmark(HOME)).unwrap();
    let stage = root.folder().join("pending");
    symlink(root.file(), &stage).unwrap();
    assert_eq!(store.edit(1, ClearHistory), Err(Error::UnsafePath));
    fs::remove_file(&stage).unwrap();
    assert_eq!(store.load().unwrap(), p);
    fs::hard_link(root.file(), &stage).unwrap();
    assert_eq!(store.load(), Err(Error::UnsafePath));
    fs::remove_file(&stage).unwrap();
    fs::set_permissions(root.file(), fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(store.load(), Err(Error::UnsafePath));
    fs::remove_file(root.file()).unwrap();
    symlink(&alias, root.file()).unwrap();
    assert_eq!(store.load(), Err(Error::UnsafePath));
}

#[test]
fn remove_visit_prunes_all_matching_tabs_in_one_revision() {
    let root = Temporary::new();
    let mut store = Store::open(&root.0, Normal).unwrap();
    let mut p = Snapshot::default();
    for cmd in [
        RecordHistory(true),
        Visit(COLOR),
        Visit(GUIDE),
        Visit(HOME),
        RecordHistory(false),
        Restore(true),
        SaveTabs(&[GUIDE, HOME, GUIDE, COLOR, HOME, GUIDE]),
        ConfirmBookmark(GUIDE),
        Rename(GUIDE, "Notes"),
    ] {
        p = store.edit(p.revision(), cmd).unwrap();
    }
    let old = p.revision();
    let removed = store.edit(old, RemoveVisit(GUIDE)).unwrap();
    assert_eq!(removed.revision(), old + 1);
    assert_eq!(removed.history(), [HOME, COLOR]);
    assert_eq!(removed.tabs(), [HOME, COLOR, HOME]);
    assert_eq!(removed.bookmarks(), p.bookmarks());
    assert!(!removed.recording() && removed.restoring());
    assert_eq!(store.edit(old, SaveTabs(p.tabs())), Err(Error::Stale));
    assert_eq!(store.edit(old, RemoveVisit(HOME)), Err(Error::Stale));
    assert_eq!(store.edit(old + 1, RemoveVisit(GUIDE)), Err(Error::Missing));
    drop(store);
    let mut store = Store::open(&root.0, Normal).unwrap();
    assert_eq!(store.load().unwrap(), removed);
    // A saved address alone never authorizes deleting a visit.
    let saved = store.edit(old + 1, SaveTabs(&[GUIDE])).unwrap();
    assert_eq!(store.edit(old + 2, RemoveVisit(GUIDE)), Err(Error::Missing));
    assert_eq!(store.load().unwrap(), saved);
}
