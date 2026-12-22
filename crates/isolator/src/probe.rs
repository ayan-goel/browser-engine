//! Fixed negative controls in the signed test build only. This code never
//! accepts a module, path, marker or callback from a document or caller.
use super::*;

fn importing(field: &str) -> Vec<u8> {
    // One legal import of type () -> (). All section lengths fit one
    // unsigned LEB byte. No start function or executable body is needed.
    let namespace = "wasi_snapshot_preview1";
    let length = namespace.len() + field.len() + 5;
    assert!(length < 128);
    let mut bytes = b"\0asm\x01\0\0\0\x01\x04\x01\x60\0\0".to_vec();
    bytes.extend([2, length as u8, 1, namespace.len() as u8]);
    bytes.extend(namespace.as_bytes());
    bytes.push(field.len() as u8);
    bytes.extend(field.as_bytes());
    bytes.extend([0, 0]);
    bytes
}

pub fn verify() -> Result<(), Reject> {
    check_storage()?;
    for field in [
        "path_open",
        "path_create_directory",
        "path_filestat_get",
        "fd_readdir",
        "fd_read",
        "fd_write",
        "sock_open",
        "sock_connect",
        "sock_listen",
        "environ_get",
        "proc_spawn",
    ] {
        let bytes = importing(field);
        if !matches!(Machine::new(&bytes, 1000), Err(Reject::Imports)) {
            return Err(Reject::InvalidModule);
        }
    }
    let mut first = Machine::new(MODULE, 1_000_000)?;
    let marker = b"only-in-the-first-guest";
    let addr = first
        .reserve
        .call(&mut first.store, marker.len() as u32 + 32)
        .map_err(|_| Reject::Trap)? as usize;
    if addr == 0 {
        return Err(Reject::Memory);
    }
    first
        .memory
        .write(&mut first.store, addr, marker)
        .map_err(|_| Reject::Memory)?;
    let visible = |m: &Machine| {
        m.memory
            .data(&m.store)
            .windows(marker.len())
            .any(|w| w == marker)
    };
    if !visible(&first) {
        return Err(Reject::Memory);
    }
    // Test both overlapping instances and a replacement after teardown.
    let second = Machine::new(MODULE, 1_000_000)?;
    if visible(&second) {
        return Err(Reject::Memory);
    }
    drop(first);
    let third = Machine::new(MODULE, 1_000_000)?;
    if visible(&third) {
        return Err(Reject::Memory);
    }
    let exhausted = Machine::new(MODULE, 0)?.process(1, [1, 2, 3], &[0; 32]);
    if !matches!(exhausted, Err(Reject::Trap)) {
        return Err(Reject::Trap);
    }
    Ok(())
}

const PROBE: &[u8] = include_bytes!(env!("BROWSER_PROBE_MODULE"));

struct Marker(std::path::PathBuf);
impl Drop for Marker {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn check_storage() -> Result<(), Reject> {
    use std::fs::File;
    use std::os::unix::fs::OpenOptionsExt;
    #[cfg(target_os = "macos")]
    let dir = {
        let root = std::env::home_dir().ok_or(Reject::Output)?;
        if !root.ends_with("Library/Containers/local.browser-engine.interpreted/Data") {
            return Err(Reject::Output);
        }
        root
    };
    #[cfg(not(target_os = "macos"))]
    let dir = std::env::temp_dir();
    // Create only our own empty file. A collision cannot confer ownership
    // of an existing path. No arbitrary marker is accepted from a caller.
    let path = dir.join(format!(
        "be-guest-control-{}-visible-to-host",
        std::process::id()
    ));
    File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .map_err(|_| Reject::Output)?;
    let marker = Marker(path);
    check_guest(&marker.0)
}

#[cfg(target_os = "macos")]
pub fn verify_launcher(build: &str) -> Result<(), Reject> {
    // The child has no environment. Sandbox inheritance does not set HOME
    // to the launcher's container. Use only the local build's fixed path.
    let root = std::path::Path::new(concat!(
        env!("HOME"),
        "/Library/Containers/local.browser-engine.launch-study.launcher/Data"
    ));
    if !root.is_absolute()
        || build.len() != 36
        || !build.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
    {
        return Err(Reject::Output);
    }
    check_guest(&root.join(format!("be-marker-{build}")))
}

fn check_guest(marker: &std::path::Path) -> Result<(), Reject> {
    use std::fs::{self, File};
    let sibling = marker.with_extension("second");
    let name = marker.to_str().ok_or(Reject::Output)?.as_bytes();
    let control = || -> Result<(), Reject> {
        if !fs::symlink_metadata(marker).is_ok_and(|m| m.is_file() && m.len() == 0)
            || File::open(marker).is_err()
            || !matches!(sibling.try_exists(), Ok(false))
        {
            return Err(Reject::Output);
        }
        Ok(())
    };
    control()?;
    let first = Machine::new(PROBE, 1_000_000)?;
    let second = Machine::new(PROBE, 1_000_000)?;
    for mut instance in [first, second] {
        denied(&mut instance, name)?;
        control()?;
    }
    denied(&mut Machine::new(PROBE, 1_000_000)?, name)?;
    control()
}

fn denied(machine: &mut Machine, path: &[u8]) -> Result<(), Reject> {
    let offset = machine
        .reserve
        .call(&mut machine.store, path.len() as u32)
        .map_err(|_| Reject::Trap)?;
    if offset == 0 {
        return Err(Reject::Request);
    }
    machine
        .memory
        .write(&mut machine.store, offset as usize, path)
        .map_err(|_| Reject::Memory)?;
    // The dedicated test operation returns one bit per Unsupported result.
    // NotFound, a closed port, a trap or missing export must never count.
    let mask = machine
        .run
        .call(&mut machine.store, (5, 1, 1, 1))
        .map_err(|_| Reject::Trap)?;
    if mask != 0x7f {
        return Err(Reject::Output);
    }
    Ok(())
}
