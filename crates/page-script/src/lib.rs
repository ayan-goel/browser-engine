//! Runs the scripts of one page against a copy of its document. The result is
//! markup again, which the sealed renderer draws like any other page.
#![deny(unsafe_code)]
mod address;
mod bridge;
mod files;
mod imports;
mod markup;
mod shown;
mod skip;
mod step;
mod vm;

use protocol::{ScriptReply, ScriptRequest};
use resources::page;
use std::time::Duration;

/// How long scripts may run: one task with its jobs, and all of them.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub task: Duration,
    pub run: Duration,
}

/// What a run did, for tests and measurements. Only the reply leaves the
/// worker.
#[derive(Debug, Default)]
pub struct Notes {
    /// Characters of text that a person could read, before and after.
    pub text: [u32; 2],
    /// The scripts met a limit before they were done.
    pub stopped: bool,
    pub reports: Vec<String>,
}

pub fn run(request: &ScriptRequest, limits: Limits) -> (ScriptReply, Notes) {
    let mut notes = Notes::default();
    // INVARIANT: A robot check is for the person. Its scripts never run
    // here, so its own message stays and nothing tries to answer it.
    if challenge(&request.html) {
        return (ScriptReply::Unchanged, notes);
    }
    let reply = match vm::run(request, limits, &mut notes) {
        Ok(vm::End::Needs(needs)) => ScriptReply::Needs(needs),
        Ok(vm::End::Document(html)) if worthwhile(&html, &notes) => {
            ScriptReply::Document(html.into_bytes())
        }
        Ok(_) => ScriptReply::Unchanged,
        Err(reason) => {
            notes.reports.push(reason);
            notes.stopped = true;
            ScriptReply::Unchanged
        }
    };
    (reply, notes)
}

fn challenge(html: &[u8]) -> bool {
    let mark = b"_cf_chl_opt";
    html.windows(mark.len()).any(|part| part == mark)
}

/// A page whose scripts fail halfway often empties itself first. What the
/// server sent is then better than what is left.
fn worthwhile(html: &str, notes: &Notes) -> bool {
    let [before, after] = notes.text;
    !notes.stopped
        && html.len() <= page::HTML
        && after > 0
        && u64::from(after) * 10 >= u64::from(before) * 6
}
