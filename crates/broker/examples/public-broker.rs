//! The synthetic child behind the app's broker service until activation.
//! Speaks the network child's wire and rules over in-memory peers.
#![deny(unsafe_code)]

#[path = "public/checks.rs"]
mod checks;
#[path = "public/confirm.rs"]
mod confirm;
#[path = "controlled-broker.rs"]
#[expect(dead_code, reason = "The fixture child also carries its self-check.")]
mod controlled;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || (cfg!(test) && args[0] != "--child") {
        checks::run();
        // Those checks hold eight children at once and close every one.
        #[cfg(feature = "launch-counts")]
        {
            let [started, gone, most] = broker::ipc::counts::read();
            assert!(started == gone && started > most && most == 8);
        }
        confirm::run();
        return ExitCode::SUCCESS;
    }
    controlled::child(&args, true)
}
