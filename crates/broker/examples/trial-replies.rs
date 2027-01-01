//! Compiled replies for the trial app (ADR 244). It speaks the app's wire
//! over in-memory peers and opens no socket. A ledger fixes the exact
//! requests of each page, so any extra one ends this process.
#![deny(unsafe_code)]

#[path = "trial/checks.rs"]
mod checks;
#[path = "trial/hop.rs"]
mod hop;
#[path = "trial/ledger.rs"]
mod ledger;
#[path = "trial/limits.rs"]
mod limits;
#[path = "trial/scripts.rs"]
mod scripts;
#[path = "trial/site.rs"]
mod site;
#[path = "../tests/support/mod.rs"]
#[expect(dead_code, reason = "The driver suite defines more faults.")]
mod support;

use broker::ipc;
use ledger::Ledger;
use std::io;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || (cfg!(test) && args[0] != "--child") {
        checks::run();
        return ExitCode::SUCCESS;
    }
    let [mode, tab, document] = args.as_slice() else {
        return ExitCode::FAILURE;
    };
    let (Ok(tab), Ok(document)) = (tab.parse(), document.parse()) else {
        return ExitCode::FAILURE;
    };
    if mode != "--child" || !ipc::guard::install() {
        return ExitCode::FAILURE;
    }
    let mut ledger = Ledger::default();
    let (input, output) = (io::stdin().lock(), io::stdout().lock());
    let served = ipc::serve_public(tab, document, input, output, |broker, work, start| {
        let step = ledger.next(&work);
        hop::drive(broker, &work, step, ledger.ids(), start)
    });
    if served.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
