//! Deliberate misbehavior of the real worker, for the signed launch study
//! only. The guest, its limits and the ordinary path stay unchanged. One
//! synthetic document number selects these, so other calls behave normally.
use std::io::{self, Write};
use std::process;
use std::time::Duration;

/// Kept in every build that has these faults. The study checks that the
/// ordinary worker does not contain it.
const MARK: &str = "V4-fault";

fn operation(ids: [u64; 3]) -> Option<u64> {
    matches!(ids, [1, 40, _]).then_some(ids[2])
}

/// Act before any input is read.
pub fn before(ids: [u64; 3]) {
    match operation(ids) {
        Some(41) => process::exit(7),
        Some(45) => helper(),
        Some(46) => replace(),
        _ => {}
    }
}

/// Act on a complete page, or change its finished reply.
pub fn after(ids: [u64; 3], reply: &mut [u8]) {
    match operation(ids) {
        // Answer for the operation before this one.
        Some(42) => reply[20..28].copy_from_slice(&41u64.to_le_bytes()),
        // Only the kernel's CPU limit or the owner can end this loop.
        Some(43) => {
            ignore_term();
            loop {
                std::hint::spin_loop();
            }
        }
        // Touch every page so the high-water mark passes the ceiling.
        Some(44) => {
            std::hint::black_box(vec![1u8; 300 << 20]);
            std::thread::sleep(Duration::from_secs(5));
        }
        _ => {}
    }
}

#[allow(unsafe_code)]
fn ignore_term() {
    // SAFETY: SIG_IGN is a disposition, not a callback. Only this
    // disposable process changes it.
    unsafe { libc::signal(libc::SIGTERM, libc::SIG_IGN) };
}

#[allow(unsafe_code)]
fn helper() {
    // SAFETY: The child calls only _exit. The parent reaps that one child.
    unsafe {
        match libc::fork() {
            0 => libc::_exit(0),
            child => libc::waitpid(child, std::ptr::null_mut(), 0),
        };
    }
}

fn replace() {
    use std::os::unix::process::CommandExt;
    // Same file and arguments except the operation, so the new image would
    // answer an ordinary page if its owner let it.
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    args[2] = "47".into();
    let path = std::env::current_exe().unwrap_or_default();
    let error = process::Command::new(path).args(args).exec();
    let _ = writeln!(io::stderr(), "{MARK} {error}");
    process::exit(8);
}
