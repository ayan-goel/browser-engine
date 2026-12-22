//! Offline broker protocol. Only the trusted harness may choose the child
//! executable and assign tab and document identities.
#[cfg(test)]
mod budget_tests;
mod child;
#[cfg(test)]
mod control_tests;
mod failure;
mod host;
#[allow(unsafe_code)]
mod launch;
mod reply;
#[cfg(test)]
mod stop_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_v2;
mod wire;
mod worker;

pub use child::serve;
#[cfg(any(test, network_child))]
pub(crate) use child::{Rules, serve_with};
pub use host::Tab;
pub(crate) use launch::Process;
pub use worker::{Budget, LeaseState};

use resources::{MediaType, Subresource, Url};
use std::io;

pub use resources::Delivery;

/// Local supervisor evidence. Never accepted or emitted on a child pipe.
#[derive(Debug, Eq, PartialEq)]
pub enum Cleanup {
    Pending,
    Wait(io::ErrorKind),
    Signal(io::ErrorKind),
    LostChild,
    Nonterminal,
    UnexpectedExit(std::process::ExitStatus),
}

impl Cleanup {
    pub(crate) fn report_on_drop(self) {
        // Drop cannot return a result. Never log the operation or panic
        // on an unavailable diagnostic stream. Tests capture injected faults.
        #[cfg(not(test))]
        {
            use std::io::Write;
            let _ = writeln!(
                io::stderr(),
                "controlled broker cleanup failed on drop: {self:?}"
            );
        }
        #[cfg(test)]
        eprintln!("controlled broker cleanup failed on drop: {self:?}");
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    Cleanup {
        operation: Option<Box<Error>>,
        failure: Cleanup,
    },
    Stale,
    /// The control stream or receipt violated the IPC contract.
    Malformed,
    /// The network protocol failed before static content was accepted.
    Protocol,
    Limit,
    Denied,
    /// HTTP 404, retained for callers that omit missing images.
    Missing,
    HttpStatus(u16),
    Certificate,
    Transport,
    Policy,
    Cancelled,
    Timeout,
    Io(io::ErrorKind),
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::TimedOut => Self::Timeout,
            io::ErrorKind::UnexpectedEof => Self::Malformed,
            kind => Self::Io(kind),
        }
    }
}

// INVARIANT: Apply the same single-origin restriction independently at
// both pipe endpoints. This fixture has no query-based actions.
fn controlled(url: &Url) -> Result<(), Error> {
    Delivery::permits_fixture(url)
        .then_some(())
        .ok_or(Error::Denied)
}
