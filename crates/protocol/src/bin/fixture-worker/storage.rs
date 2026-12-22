//! Test-only check of shared storage under the development bundle identity.
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

fn marker() -> PathBuf {
    let nonce = std::env::args().nth(2).unwrap();
    assert_eq!(nonce.len(), 8);
    assert!(nonce.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    // Never fall back to a user-supplied directory or the global temporary area.
    let root = std::env::home_dir().unwrap();
    assert!(root.ends_with("Library/Containers/local.browser-engine.fixture-worker/Data"));
    root.join(format!("be-sentinel-{nonce}"))
}

pub(super) fn create() {
    let mut file = File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(marker())
        .unwrap();
    // An empty name can itself carry state. Test file growth separately.
    println!("created");
    file.write_all(b"x").unwrap();
}

pub(super) fn inspect() {
    let path = marker();
    let marker = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)
        .unwrap();
    let info = marker.metadata().unwrap();
    assert!(info.is_file());
    fs::remove_file(path).unwrap();
    assert_eq!(info.len(), 0);
}
