//! Test-only entry point for the embedded Wasmi renderer.
#![deny(unsafe_code)]
use std::io::{self, Read, Write};
use std::process::{self, ExitCode};
use std::time::{Duration, Instant};

mod access;
#[path = "../../crates/protocol/src/bin/fixture-worker/limits.rs"]
mod limits;

#[path = "../../crates/isolator/src/resident.rs"]
mod resident;
use resident::check_peak;

fn paint(deadline: Instant) -> Option<()> {
    let mut args = std::env::args().skip(1);
    let mut number = || args.next()?.parse::<u64>().ok().filter(|n| *n != 0);
    let ids = [number()?, number()?, number()?];
    let mode = match args.next()?.as_str() {
        "--raster" => 2,
        "--sheets" => 3,
        "--images" => 4,
        _ => return None,
    };
    if args.next().is_some() {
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
    if mode == 2 && ids == [1, 32, 32] {
        let paused = isolator::pause_paint(&request).ok()?;
        check_peak();
        // Only this row has a private progress pipe on stderr. Preserve the
        // suspended guest without sending even a partial frame on stdout.
        let mut proof = [0; 8];
        proof[..4].copy_from_slice(&paused.counts[0].to_le_bytes());
        proof[4..].copy_from_slice(&paused.counts[1].to_le_bytes());
        io::stderr().lock().write_all(&proof).ok()?;
        // Launcher loss must not leave a parked child behind. An ordinary
        // exit, including this timeout, never satisfies the stop control.
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            std::thread::park_timeout(remaining);
        }
        drop(paused);
        return None;
    }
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
    // This signed test job finishes rendering but dies before publishing.
    // Only its exact wait status and empty output can fail the pending reload.
    if mode == 2 && ids == [3, 3, 3] {
        process::exit(73);
    }
    io::stdout().lock().write_all(&frame).ok()
}

fn main() -> ExitCode {
    let deadline = Instant::now() + Duration::from_secs(5);
    if !limits::install(3) {
        return ExitCode::FAILURE;
    }
    if !resident::start(deadline) {
        return ExitCode::FAILURE;
    }
    match paint(deadline) {
        Some(()) => ExitCode::SUCCESS,
        None => ExitCode::FAILURE,
    }
}
