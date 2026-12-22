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
