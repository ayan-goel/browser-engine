//! Trusted Darwin wrapper only. The guest has no host imports.
use std::{
    process,
    time::{Duration, Instant},
};

/// The guest's memory, the packet, its reply and the interpreter together.
/// The launcher compares the same number at reap.
const PEAK: libc::c_long = 384 << 20;

#[allow(unsafe_code)]
pub fn check_peak() {
    let mut usage = std::mem::MaybeUninit::uninit();
    // SAFETY: Darwin synchronously fills the aligned rusage on success.
    // A failed sample or excessive high-water mark invalidates the child.
    unsafe {
        if libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) != 0
            || !(1..=PEAK).contains(&usage.assume_init().ru_maxrss)
        {
            process::exit(1);
        }
    }
}

#[allow(unsafe_code)]
fn orphaned(parent: libc::pid_t) -> bool {
    // The launcher closes this worker's input after the request, so only
    // the reply pipe and the parent's number can show that it died. It
    // keeps the read end open until this process has been reaped.
    let mut reply = libc::pollfd {
        fd: libc::STDOUT_FILENO,
        events: libc::POLLOUT | libc::POLLHUP,
        revents: 0,
    };
    let closed = libc::POLLHUP | libc::POLLERR | libc::POLLNVAL;
    // SAFETY: getppid has no preconditions and poll borrows exactly one
    // initialized entry for this call.
    unsafe {
        libc::getppid() != parent || libc::poll(&mut reply, 1, 0) < 0 || reply.revents & closed != 0
    }
}

/// Watch the deadline, the memory ceiling and the parent for as long as
/// this process lives. The guest cannot reach or stop this thread.
#[allow(unsafe_code)]
pub fn start(deadline: Instant) -> bool {
    check_peak();
    // SAFETY: getppid has no preconditions.
    let parent = unsafe { libc::getppid() };
    // The launcher independently checks wait4 at reap. A high-water mark
    // retains brief excursions even between these live samples.
    std::thread::Builder::new()
        .spawn(move || {
            loop {
                if Instant::now() >= deadline || orphaned(parent) {
                    process::exit(1);
                }
                check_peak();
                std::thread::sleep(Duration::from_millis(5));
            }
        })
        .is_ok()
}
