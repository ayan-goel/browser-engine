//! Trusted Darwin wrapper only. The guest has no host imports.
use std::{
    process,
    time::{Duration, Instant},
};

#[allow(unsafe_code)]
pub fn check_peak() {
    let mut usage = std::mem::MaybeUninit::uninit();
    // SAFETY: Darwin synchronously fills the aligned rusage on success.
    // A failed sample or excessive high-water mark invalidates the child.
    unsafe {
        if libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) != 0
            || !(1..=256 << 20).contains(&usage.assume_init().ru_maxrss)
        {
            process::exit(1);
        }
    }
}

pub fn start(deadline: Instant) -> bool {
    check_peak();
    // The launcher independently checks wait4 at reap. A high-water mark
    // retains brief excursions even between these live samples.
    std::thread::Builder::new()
        .spawn(move || {
            loop {
                if Instant::now() >= deadline {
                    process::exit(1);
                }
                check_peak();
                std::thread::sleep(Duration::from_millis(5));
            }
        })
        .is_ok()
}
