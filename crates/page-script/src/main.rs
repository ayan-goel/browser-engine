//! One run of one page's scripts in a process of its own. It takes one
//! packet, answers with one packet and exits. Its launcher starts it paused,
//! checks the running image and gives it two pipes and nothing else.
#![deny(unsafe_code)]

#[cfg(feature = "denial-root-test")]
compile_error!("This worker must use the full confinement check.");

// The same checks as the other script workers, from their reviewed source.
#[allow(dead_code)]
#[path = "../../script/src/local/confine.rs"]
mod confine;
#[path = "../../script/src/public/continuity.rs"]
mod continuity;
#[allow(dead_code)]
#[path = "../../script/src/public/streams.rs"]
mod streams;

mod runtime {
    pub enum Failure {
        Sandbox,
    }
}

use page_script::{Limits, run};
use protocol::{Operation, ScriptRequest};
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Duration;

/// The watchdog ends the process two seconds after it started. Stop the
/// scripts first, with time left to read the document back.
///
/// One task may use all of it. Ayan approved that on 2026-12-31, because
/// most public pages start with one long task.
const RUN: Duration = Duration::from_millis(1_500);

fn operation() -> Option<Operation> {
    let mut args = std::env::args().skip(1);
    let mut number = || args.next()?.parse::<u64>().ok();
    let id = Operation::new(number()?, number()?, number()?).ok()?;
    (args.next().as_deref() == Some("--page-script") && args.next().is_none()).then_some(id)
}

fn serve() -> Option<()> {
    let id = operation()?;
    if !streams::exchange() {
        return None;
    }
    // INVARIANT: No byte of the page is read before the sandbox denials,
    // the descriptor limits and the independent watchdog are all in place.
    let _watch = confine::enter_while(continuity::watcher()).ok()?;
    let request = ScriptRequest::read(io::stdin().lock(), id).ok()?;
    let limits = Limits {
        task: RUN,
        run: RUN,
    };
    let (reply, _) = run(&request, limits);
    let mut packet = Vec::new();
    reply.write(&mut packet, id).ok()?;
    let mut output = io::stdout().lock();
    output.write_all(&packet).ok()?;
    output.flush().ok()
}

fn main() -> ExitCode {
    // A panic message could carry page text.
    std::panic::set_hook(Box::new(|_| {}));
    match serve() {
        Some(()) => ExitCode::SUCCESS,
        None => ExitCode::FAILURE,
    }
}
