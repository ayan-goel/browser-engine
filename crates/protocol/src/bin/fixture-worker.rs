#![deny(unsafe_code)]

use protocol::{
    Error, Operation,
    render::{self, Mode},
};
use std::io;
use std::process::ExitCode;

#[cfg(target_os = "macos")]
#[path = "fixture-worker/limits.rs"]
mod limits;

#[cfg(all(target_os = "macos", feature = "sandbox-test"))]
#[path = "fixture-worker/probe.rs"]
mod probe;

#[cfg(all(target_os = "macos", feature = "sandbox-test"))]
#[path = "fixture-worker/storage.rs"]
mod storage;

fn serve() -> Result<(), Error> {
    let mut args = std::env::args().skip(1);
    let mut next = || {
        args.next()
            .and_then(|s| s.parse().ok())
            .ok_or(Error::Unauthorized)
    };
    let expected = Operation::new(next()?, next()?, next()?)?;
    // The trusted launcher selects a single decoder before any bytes arrive.
    let mode = match (args.next().as_deref(), args.next()) {
        (None, None) => Mode::Layout,
        (Some("--sheets"), None) => Mode::Sheets,
        (Some("--images"), None) => Mode::Images,
        (Some("--raster"), None) => Mode::Raster,
        (Some("--page-sheets"), None) => Mode::PageSheets,
        (Some("--page-images"), None) => Mode::PageImages,
        (Some("--page"), None) => Mode::Page,
        _ => return Err(Error::Unauthorized),
    };
    render::serve(mode, expected, io::stdin().lock(), io::stdout().lock())
}

fn main() -> ExitCode {
    #[cfg(target_os = "macos")]
    if !limits::install(3) {
        return ExitCode::FAILURE;
    }
    #[cfg(all(target_os = "macos", feature = "sandbox-test"))]
    match std::env::args().nth(1).as_deref() {
        Some("--sandbox-probe") => return probe::check(),
        Some("--cpu-probe") => {
            // Stop the synthetic loop even if CPU signal delivery regresses.
            let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while std::time::Instant::now() < end {
                std::hint::spin_loop();
            }
            return ExitCode::FAILURE;
        }
        Some("--create-marker") => {
            storage::create();
            return ExitCode::SUCCESS;
        }
        Some("--inspect-marker") => {
            storage::inspect();
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    if serve().is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
