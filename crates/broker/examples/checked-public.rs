//! Test-only denial companion. The packaged child has no access probe.
#![deny(unsafe_code)]

#[path = "../../../tests/launch-study/access.rs"]
mod access;
#[path = "controlled-broker.rs"]
#[expect(dead_code, reason = "The fixture child also carries its self-check.")]
mod controlled;

use std::io::ErrorKind;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--positive-control") if args.len() == 1 && access::check(None) => ExitCode::SUCCESS,
        Some("--child") if access::check(Some(ErrorKind::PermissionDenied)) => {
            controlled::child(&args, true)
        }
        _ => ExitCode::FAILURE,
    }
}
