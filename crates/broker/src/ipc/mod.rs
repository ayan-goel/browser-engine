//! Offline broker protocol. Only the trusted harness may choose the child
//! executable and assign tab and document identities.
mod child;
mod host;
#[cfg(test)]
mod tests;
mod wire;

pub use child::serve;
pub use host::Tab;

use resources::{MediaType, Subresource};
use std::io;

pub struct Delivery {
    pub media: MediaType,
    pub body: Vec<u8>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    Stale,
    Malformed,
    Limit,
    Denied,
    Missing,
    Failed,
    Cancelled,
    Timeout,
    Io(io::ErrorKind),
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::UnexpectedEof => Self::Malformed,
            kind => Self::Io(kind),
        }
    }
}
