//! Only a private disposable directory is used. No network calls.
use super::*;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::sync::atomic::{AtomicU64, Ordering};

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("browser-security-{}-{number}", std::process::id()));
        DirBuilder::new().mode(0o700).create(&root).unwrap();
        Self(root)
    }

    fn store(&self) -> io::Result<Store> {
        Store::open(&self.0)
    }

    fn record(&self) -> PathBuf {
        self.0.join(DIRECTORY).join(RECORD)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn an_attempt_survives_reopen_and_the_lock_survives_rename() {
    let temp = Temp::new();
    let first = temp.store().unwrap();
    assert!(first.created);
    first.write(b"reserved", || Ok(())).unwrap();
    assert!(temp.store().is_err());
    assert_eq!(first.read().unwrap(), b"reserved");
    assert_eq!(fs::metadata(temp.record()).unwrap().mode() & 0o777, 0o600);
    drop(first);
    let again = temp.store().unwrap();
    assert!(!again.created);
    assert_eq!(again.read().unwrap(), b"reserved");
    assert!(
        again
            .write(b"expired", || Err(io::ErrorKind::InvalidData.into()))
            .is_err()
    );
    assert_eq!(again.read().unwrap(), b"reserved");
    again.write(b"verified", || Ok(())).unwrap();
    assert_eq!(again.read().unwrap(), b"verified");
}

#[test]
fn missing_linked_or_shared_records_never_become_first_use() {
    let temp = Temp::new();
    let path = temp.record();
    let original = temp.store().unwrap();
    original.write(b"data", || Ok(())).unwrap();
    drop(original);
    let other = temp.0.join("other");
    fs::hard_link(&path, &other).unwrap();
    assert!(temp.store().unwrap().read().is_err());
    fs::remove_file(&path).unwrap();
    let missing = temp.store().unwrap();
    assert!(!missing.created && missing.read().is_err());
    drop(missing);
    symlink(&other, &path).unwrap();
    assert!(temp.store().unwrap().read().is_err());
    fs::remove_file(&path).unwrap();
    fs::rename(other, &path).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(temp.store().unwrap().read().is_err());
}

#[test]
fn private_directory_and_size_limits_are_mandatory() {
    let temp = Temp::new();
    let store = temp.store().unwrap();
    let oversize = File::create(temp.record()).unwrap();
    oversize
        .set_permissions(fs::Permissions::from_mode(0o600))
        .unwrap();
    oversize.set_len(MAX_RECORD + 1).unwrap();
    assert!(store.read().is_err());
    drop(store);
    fs::set_permissions(temp.0.join(DIRECTORY), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(temp.store().is_err());
    let linked = Temp::new();
    symlink(&temp.0, linked.0.join(DIRECTORY)).unwrap();
    assert!(linked.store().is_err());
}

#[test]
fn an_invalid_installation_never_starts_a_worker_or_saves_a_page() {
    use crate::{ipc::Error, pool::Pool};
    use std::sync::atomic::AtomicBool;
    extern "C" fn refuse(_: i32) -> bool {
        false
    }
    let temp = Temp::new();
    let tool = temp.0.join("no executable");
    let pool = Pool::browser(&tool, refuse, &temp.0, b"malformed").unwrap();
    let mut tab = pool.tab().unwrap();
    let stop = AtomicBool::new(false);
    let address = "https://fixture.test/somewhere?q=private";
    for document in 1..=2 {
        assert_eq!(
            tab.navigate(document, address, &stop).err(),
            Some(Error::Certificate)
        );
        assert!(!tab.occupied());
        assert!(tab.terminal(document).is_none());
    }
    assert!(!temp.record().exists());
    assert!(
        fs::read_dir(temp.0.join(DIRECTORY))
            .unwrap()
            .next()
            .is_none()
    );
}

#[test]
fn stop_and_forbidden_addresses_do_not_even_open_the_store() {
    use crate::{ipc::Error, pool::Pool};
    use std::sync::atomic::AtomicBool;
    extern "C" fn refuse(_: i32) -> bool {
        false
    }
    let temp = Temp::new();
    let pool = Pool::browser(&temp.0.join("not used"), refuse, &temp.0, b"malformed").unwrap();
    let mut tab = pool.tab().unwrap();
    assert_eq!(
        tab.navigate(1, "https://fixture.test/", &AtomicBool::new(true))
            .err(),
        Some(Error::Cancelled)
    );
    assert_eq!(
        tab.navigate(2, "https://127.0.0.1/", &AtomicBool::new(false))
            .err(),
        Some(Error::Denied)
    );
    assert!(!temp.0.join(DIRECTORY).exists());
}
