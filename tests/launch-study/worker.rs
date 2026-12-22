//! Test-only entry point for the unmodified, embedded Wasmi library.
#![deny(unsafe_code)]
use std::io::{self, Read, Write};
use std::process::{self, ExitCode};
use std::time::Duration;

mod access;
#[path = "../../crates/protocol/src/bin/fixture-worker/limits.rs"]
mod limits;

#[allow(unsafe_code)]
fn check_peak() {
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

fn paint() -> Option<()> {
    let mut args = std::env::args().skip(1);
    let mut number = || args.next()?.parse::<u64>().ok().filter(|n| *n != 0);
    let ids = [number()?, number()?, number()?];
    let mode = args.next()?.parse::<u32>().ok()?;
    if !(2..=4).contains(&mode) || args.next().is_some() {
        return None;
    }
    // Check for surplus even if the parent enforced the ceiling. No
    // short read may be mistaken for the end of a complete packet.
    let mut request = Vec::new();
    io::stdin()
        .lock()
        .take((isolator::MAX_REQUEST + 1) as u64)
        .read_to_end(&mut request)
        .ok()?;
    let frame = isolator::serve(mode, ids, &request).ok()?;
    // Never release a reply when a native access attempt succeeds or
    // the driver has failed to supply a working control.
    if !access::check(Some(io::ErrorKind::PermissionDenied)) {
        return None;
    }
    // Only this build knows the launcher marker. A missing native positive
    // control or any unexpected guest result invalidates the entire reply.
    if ids[0] == 2 {
        isolator::verify_launcher(env!("BROWSER_LAUNCH_BUILD")).ok()?;
    }
    check_peak();
    io::stdout().lock().write_all(&frame).ok()
}

fn main() -> ExitCode {
    if !limits::install() {
        return ExitCode::FAILURE;
    }
    check_peak();
    // Darwin reports peak bytes. The launcher independently checks the
    // kernel's final peak at reap, including time between live samples.
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_millis(5));
            check_peak();
        }
    });
    match paint() {
        Some(()) => ExitCode::SUCCESS,
        None => ExitCode::FAILURE,
    }
}
