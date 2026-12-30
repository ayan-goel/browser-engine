//! The process owns pipes and trusted launch arguments. The renderer has
//! no native entry point and can communicate only through linear memory.
#![deny(unsafe_code)]
use std::{
    io::{self, Read, Write},
    process::ExitCode,
};

#[cfg(target_os = "macos")]
#[path = "../../protocol/src/bin/fixture-worker/limits.rs"]
mod limits;

#[cfg(target_os = "macos")]
mod resident;

#[cfg(all(target_os = "macos", feature = "launch-faults"))]
mod faults;

#[cfg(all(target_os = "macos", feature = "paint-checkpoint"))]
#[allow(unsafe_code)]
fn hold_paint(packet: &[u8]) -> Option<()> {
    let paint = isolator::pause_page(packet).ok()?;
    // SAFETY: SIG_IGN is a Darwin disposition, not a callback. Only this
    // disposable test process changes it, after painting and before proof.
    if unsafe { libc::signal(libc::SIGTERM, libc::SIG_IGN) } == libc::SIG_ERR {
        return None;
    }
    resident::check_peak();
    let [before, after] = paint.counts;
    let mut output = io::stdout().lock();
    output.write_all(b"V4-paint").ok()?;
    output.write_all(&before.to_le_bytes()).ok()?;
    output.write_all(&after.to_le_bytes()).ok()?;
    output.flush().ok()?;
    // Outlast the 250 ms cleanup allowance with the invocation suspended.
    // A resistant Foundation child exits on its own without a reply.
    std::thread::sleep(std::time::Duration::from_millis(1500));
    drop(paint);
    None
}

fn execute() -> Option<()> {
    let mut args = std::env::args().skip(1);
    let mut number = || args.next()?.parse::<u64>().ok().filter(|n| *n != 0);
    let ids = [number()?, number()?, number()?];
    let mode = match (args.next().as_deref(), args.next()) {
        (None, None) => 1,
        (Some("--raster"), None) => 2,
        (Some("--sheets"), None) => 3,
        (Some("--images"), None) => 4,
        (Some("--page-sheets"), None) => 6,
        (Some("--page-images"), None) => 7,
        (Some("--page"), None) => 8,
        (Some("--page-scaled"), None) => 9,
        (Some("--page-panned"), None) => 10,
        _ => return None,
    };
    #[cfg(all(target_os = "macos", feature = "launch-faults"))]
    faults::before(ids);
    let mut packet = Vec::new();
    io::stdin()
        .lock()
        .take((isolator::MAX_REQUEST + 1) as u64)
        .read_to_end(&mut packet)
        .ok()?;
    #[cfg(all(target_os = "macos", feature = "paint-checkpoint"))]
    if mode == 8 && ids == [1, 32, 32] {
        return hold_paint(&packet);
    }
    #[cfg_attr(
        not(all(target_os = "macos", feature = "launch-faults")),
        expect(unused_mut)
    )]
    let mut output = isolator::serve(mode, ids, &packet).ok()?;
    #[cfg(all(target_os = "macos", feature = "launch-faults"))]
    faults::after(ids, &mut output);
    #[cfg(target_os = "macos")]
    resident::check_peak();
    io::stdout().lock().write_all(&output).ok()
}

fn main() -> ExitCode {
    #[cfg(target_os = "macos")]
    if !limits::install(10)
        || !resident::start(std::time::Instant::now() + std::time::Duration::from_secs(12))
    {
        return ExitCode::FAILURE;
    }
    #[cfg(feature = "denial-probe")]
    if std::env::args().nth(1).as_deref() == Some("--denial-probe") {
        return match isolator::verify() {
            Ok(()) => {
                println!(
                    "Denied 7 operations across 3 instances and 11 host imports, isolated overlapping and replacement memory, stopped on fuel exhaustion"
                );
                ExitCode::SUCCESS
            }
            Err(reason) => {
                eprintln!("Isolation check failed: {reason:?}");
                ExitCode::FAILURE
            }
        };
    }
    match execute() {
        Some(()) => ExitCode::SUCCESS,
        None => ExitCode::FAILURE,
    }
}
