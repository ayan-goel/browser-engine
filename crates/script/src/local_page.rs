//! One picked document in one disposable process. The reader never links
//! this executable and nothing here receives a path.
#![deny(unsafe_code)]

mod admission;
mod dom;
mod local;
// The binding module fills this slot with local edits only. It has no
// submission or fetch, unlike the synthetic transport of the fixtures.
#[path = "local/fields.rs"]
mod offline;
// Compiled cases use the stricter task entry points in the same file.
#[allow(dead_code)]
mod runtime;

use std::process::ExitCode;

fn main() -> ExitCode {
    // A panic message could quote page text. Report only the status.
    std::panic::set_hook(Box::new(|_| {}));
    let mut args = std::env::args().skip(1);
    let (Some(ticket), None) = (args.next(), args.next()) else {
        return ExitCode::from(runtime::Failure::Unknown as u8);
    };
    match local::run(&ticket) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => ExitCode::from(reason as u8),
    }
}
