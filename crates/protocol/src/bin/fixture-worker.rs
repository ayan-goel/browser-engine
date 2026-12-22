#![deny(unsafe_code)]

use engine::{css, html, styled};
use protocol::{Error, Failure, Frame, Operation, Reply, Request, TextRun};
use std::io::{self, Write};
use std::process::ExitCode;

#[path = "fixture-worker/discover.rs"]
mod discover;
#[path = "fixture-worker/raster.rs"]
mod raster;

#[cfg(target_os = "macos")]
#[path = "fixture-worker/limits.rs"]
mod limits;

#[cfg(all(target_os = "macos", feature = "sandbox-test"))]
#[path = "fixture-worker/probe.rs"]
mod probe;

#[cfg(all(target_os = "macos", feature = "sandbox-test"))]
#[path = "fixture-worker/storage.rs"]
mod storage;

fn layout(request: Request) -> Reply {
    let Ok(document) = html::parse([request.html.as_slice()], None) else {
        return Reply::Failed(Failure::Document);
    };
    // Never resolve linked resources. Fixed advances isolate wrapping from
    // platform font access and keep geometry reproducible across test hosts.
    let styles = css::compute(&document, &|_| None);
    let scene = styled::layout(&document, &styles, request.width.into(), &|text, _| {
        text.chars().count() as f64 * 10.
    });
    let runs = scene
        .runs
        .into_iter()
        .map(|run| TextRun {
            x: run.x,
            y: run.y,
            width: run.width,
            height: run.height,
            text: run.text,
        })
        .collect();
    Reply::Frame(Frame {
        height: scene.height,
        runs,
    })
}

fn serve() -> Result<(), Error> {
    let mut args = std::env::args().skip(1);
    let mut next = || {
        args.next()
            .and_then(|s| s.parse().ok())
            .ok_or(Error::Unauthorized)
    };
    let expected = Operation::new(next()?, next()?, next()?)?;
    // The trusted launcher selects a single decoder before any bytes arrive.
    match (args.next().as_deref(), args.next()) {
        (None, None) => {}
        (Some("--sheets"), None) => return discover::serve(expected, protocol::Phase::Sheets),
        (Some("--images"), None) => return discover::serve(expected, protocol::Phase::Images),
        (Some("--raster"), None) => return raster::serve(expected),
        _ => return Err(Error::Unauthorized),
    }
    let request = Request::read(io::stdin().lock(), expected)?;
    let mut output = io::stdout().lock();
    match layout(request).write(&mut output, expected) {
        // Only preflight failure leaves the pipe untouched. Never append a
        // fallback response after an I/O failure or incomplete write.
        Err(Error::Limit) => Reply::Failed(Failure::Layout).write(&mut output, expected)?,
        result => result?,
    }
    output.flush()?;
    Ok(())
}

fn main() -> ExitCode {
    #[cfg(target_os = "macos")]
    if !limits::install() {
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
