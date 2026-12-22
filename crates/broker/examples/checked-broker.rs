//! Test-only companion to the in-memory peer. This executable is built
//! for one controlled Mac study and never embedded in the browser.
#![forbid(unsafe_code)]

#[path = "../../../tests/launch-study/access.rs"]
mod access;
#[path = "controlled-broker.rs"]
mod controlled;

use std::io::ErrorKind;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        // The harness exercises the same binary before signing. A closed
        // listener or inaccessible control file invalidates the whole run.
        Some("--positive-control") if args.next().is_none() && access::check(None) => {
            ExitCode::SUCCESS
        }
        Some("--child") if access::check(Some(ErrorKind::PermissionDenied)) => controlled::main(),
        _ => ExitCode::FAILURE,
    }
}
