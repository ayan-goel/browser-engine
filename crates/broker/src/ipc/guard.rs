//! What a broker child does to itself before it reads its first request.
use std::process;
use std::time::Duration;

#[cfg(target_os = "macos")]
#[path = "../../../protocol/src/bin/fixture-worker/limits.rs"]
mod limits;

/// Install the worker limits and leave when the owner does. The child must
/// refuse to serve on false. Call this once, before touching standard input.
pub fn install() -> bool {
    // Linux runs unsigned test children only and keeps the shared default.
    #[cfg(target_os = "macos")]
    if !limits::install(3) || !peak_allowed() {
        return false;
    }
    std::thread::Builder::new().spawn(watch).is_ok()
}

fn watch() {
    loop {
        if owner_gone() {
            // An idle child sees the same end of input and finishes cleanly.
            // A busy one never reads again and has nobody left to answer.
            std::thread::sleep(Duration::from_millis(20));
            process::exit(1);
        }
        #[cfg(target_os = "macos")]
        if !peak_allowed() {
            process::exit(1);
        }
    }
}

/// The owner keeps the only writer until this child is gone, so a hangup
/// means that the owner died. Waits up to 100 ms, which also paces the
/// memory check. The high-water mark keeps any excess between two checks.
fn owner_gone() -> bool {
    let mut input = libc::pollfd {
        fd: libc::STDIN_FILENO,
        // Darwin reports a hangup only when asked for it.
        events: libc::POLLHUP,
        revents: 0,
    };
    // SAFETY: poll borrows exactly one initialized entry for this call.
    let found = unsafe { libc::poll(&mut input, 1, 100) };
    if input.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0 {
        return true;
    }
    if found != 0 {
        // A signal or unread input can end the wait early. Do not spin.
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

#[cfg(target_os = "macos")]
fn peak_allowed() -> bool {
    let mut usage = std::mem::MaybeUninit::uninit();
    // SAFETY: Darwin fills the aligned structure before returning zero.
    unsafe {
        libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) == 0
            && (1..=256 << 20).contains(&usage.assume_init().ru_maxrss)
    }
}
