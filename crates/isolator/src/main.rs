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
        _ => return None,
    };
    let mut packet = Vec::new();
    io::stdin()
        .lock()
        .take((isolator::MAX_REQUEST + 1) as u64)
        .read_to_end(&mut packet)
        .ok()?;
    let output = isolator::serve(mode, ids, &packet).ok()?;
    #[cfg(target_os = "macos")]
    resident::check_peak();
    io::stdout().lock().write_all(&output).ok()
}

fn main() -> ExitCode {
    #[cfg(target_os = "macos")]
    if !limits::install()
        || !resident::start(std::time::Instant::now() + std::time::Duration::from_secs(5))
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
