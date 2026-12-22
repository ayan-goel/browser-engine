//! Offline broker protocol. Only the trusted harness may choose the child
//! executable and assign tab and document identities.
mod child;
#[cfg(test)]
mod control_tests;
mod failure;
mod host;
mod reply;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_v2;
mod wire;
mod worker;

pub use child::serve;
pub use host::Tab;

use resources::{MediaType, Subresource, Url};
use std::io;

/// A complete reply for one exchange. The caller must still check the active
/// generation before committing a prepared frame or changing browser history.
pub struct Delivery {
    pub tab: u64,
    pub document: u64,
    pub sequence: u64,
    pub role: Option<Subresource>,
    pub final_url: Url,
    pub media: MediaType,
    pub body: Vec<u8>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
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
    if url.origin().host() != "fixture.test"
        || url.origin().port() != Some(443)
        || url.request_target().contains('?')
    {
        return Err(Error::Denied);
    }
    Ok(())
}
