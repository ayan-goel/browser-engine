//! One request and one unprivileged response per private fixture pipe pair.
#![forbid(unsafe_code)]

mod frame;
mod harness;
mod supervisor;
mod wire;

pub use frame::{Frame, TextRun};
pub use harness::FixtureTab;
pub use wire::{Operation, Reply, Request};

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Document,
    Layout,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Io(std::io::ErrorKind),
    Unauthorized,
    Malformed,
    Limit,
    Rejected(Failure),
    WorkerExit,
    Timeout,
    Cancelled,
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::UnexpectedEof => Self::Malformed,
            kind => Self::Io(kind),
        }
    }
}
