//! Offline broker protocol. Only the trusted harness may choose the child
//! executable and assign tab and document identities.
mod ahead;
#[cfg(test)]
mod ahead_tests;
#[cfg(test)]
mod budget_tests;
mod child;
mod contract;
#[cfg(test)]
mod control_tests;
#[cfg(feature = "launch-counts")]
pub mod counts;
mod failure;
#[allow(unsafe_code)]
pub mod guard;
mod host;
#[allow(unsafe_code)]
mod launch;
#[cfg(test)]
mod policy_tests;
#[cfg(test)]
mod public_tests;
mod reply;
#[cfg(test)]
mod script_tests;
#[cfg(test)]
mod stop_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_v2;
#[cfg(test)]
mod weight_tests;
mod wire;
mod worker;

pub use ahead::{Desk, serve_ahead};
pub use child::{serve, serve_public};
pub(crate) use contract::Contract;
pub use host::Tab;
pub use launch::Confirm;
pub(crate) use launch::Process;
pub(crate) use worker::update::retrieve;
pub use worker::{Budget, LeaseState};

use resources::{MediaType, Subresource, Url};
use std::io;

pub use resources::Delivery;

/// One owned child's terminal wait. CPU includes user and system time.
/// An abnormal exit can have valid measurements. Always check cleanup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Terminal {
    pub status: std::process::ExitStatus,
    pub cpu_micros: u64,
    pub peak_bytes: u64,
}

/// Local supervisor evidence. Never accepted or emitted on a child pipe.
#[derive(Debug, Eq, PartialEq)]
pub enum Cleanup {
    Pending,
    Wait(io::ErrorKind),
    Signal(io::ErrorKind),
    LostChild,
    Nonterminal,
    InvalidUsage(std::process::ExitStatus),
    UnexpectedExit(std::process::ExitStatus),
    /// The confirmed child went over a worker ceiling.
    Excess(Terminal),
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
    /// The child's running image was not confirmed or has changed.
    Untrusted,
    /// The control stream or receipt violated the IPC contract.
    Malformed,
    /// The network protocol failed before static content was accepted.
    Protocol,
    Limit,
    /// One sheet or image exceeds what a page may carry. The page goes on.
    Oversize,
    Denied,
    /// HTTP 404, retained for callers that omit missing images.
    Missing,
    HttpStatus(u16),
    /// The document redirects to another origin. This child is finished and
    /// has not contacted it.
    Moved(Url),
    Certificate,
    /// The name has no usable address.
    Dns,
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
