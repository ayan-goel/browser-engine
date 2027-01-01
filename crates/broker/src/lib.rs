//! Synchronous driver for a single controlled broker hop. No built-in network.
//! Socket code exists only in unit tests and under `--cfg network_child`.
#![deny(unsafe_code)]

mod channel;
mod driver;
pub mod ipc;
pub mod security;

pub use channel::{Channel, ControlledIo};
use driver::{Books, Hop};
use resources::broker::{Broker, BrokerError, Completion, Failure, Ticket};
use std::io::ErrorKind;
use std::net::SocketAddr;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// The trusted harness owns the resolver independently of page data.
/// Use a fresh cancellation flag and query pair per hop. Elapsed time must use
/// the same monotonic origin as dispatch, including time already spent queued.
pub struct Controls<'a> {
    pub resolver: SocketAddr,
    pub ids: [u16; 2],
    pub elapsed: &'a dyn Fn() -> Duration,
    pub cancelled: &'a AtomicBool,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    Broker(BrokerError),
    Exchange(transport::Error),
    Cancelled,
    PeerMismatch,
    DatagramSize,
    Io(ErrorKind),
    /// The system resolver failed or knows no address for the name.
    Lookup(ErrorKind),
}

impl From<BrokerError> for Error {
    fn from(error: BrokerError) -> Self {
        Self::Broker(error)
    }
}

impl From<transport::Error> for Error {
    fn from(error: transport::Error) -> Self {
        match error {
            transport::Error::Broker(error) => Self::Broker(error),
            other => Self::Exchange(other),
        }
    }
}

#[must_use = "Handle timeouts for other requests even when this hop succeeds"]
pub struct Outcome {
    pub result: Result<Completion, Error>,
    pub other_timeouts: Vec<Failure>,
}

/// Drive a controlled ticket with only the reviewed Mozilla root subset.
/// After a redirect, dispatch again with new controls. Run off the UI thread.
pub fn drive(
    broker: &mut Broker,
    ticket: Ticket,
    controls: Controls<'_>,
    io: &mut impl ControlledIo,
) -> Outcome {
    run(broker, ticket, controls, io, tls::Trust::Mozilla)
}

/// Only the in-memory reference peer needs private trust. Keeping its
/// anchor out of Controls prevents a shared dispatch path or IPC receipt
/// from silently overriding the ordinary driver's root set.
pub fn drive_fixture(
    broker: &mut Broker,
    ticket: Ticket,
    controls: Controls<'_>,
    io: &mut impl ControlledIo,
    root: &[u8],
) -> Outcome {
    run(broker, ticket, controls, io, tls::Trust::Explicit(root))
}

fn run(
    broker: &mut Broker,
    ticket: Ticket,
    controls: Controls<'_>,
    io: &mut impl ControlledIo,
    trust: tls::Trust<'_>,
) -> Outcome {
    let mut hop = Hop {
        broker,
        ticket,
        elapsed: controls.elapsed,
        cancelled: controls.cancelled,
        wait: |_, _| Ok(driver::WAIT),
        other_timeouts: Vec::new(),
    };
    let result = hop.run(controls.resolver, controls.ids, io, trust);
    settle(hop, result)
}

fn settle<B: Books>(mut hop: Hop<'_, B>, result: Result<Completion, Error>) -> Outcome {
    match result {
        // A duplicate driver never acquired the ticket. Leave its owner intact.
        Ok(_) | Err(Error::Broker(BrokerError::AlreadyPinned | BrokerError::Resolving)) => {}
        Err(_) => {
            // INVARIANT: Retire by exact hop. A timeout or protocol error can
            // already have retired it, and a replacement must remain untouched.
            let ticket = hop.ticket;
            let _ = hop.broker.with(|broker| broker.transport_failed(ticket));
        }
    }
    Outcome {
        result,
        other_timeouts: hop.other_timeouts,
    }
}

// INVARIANT: A compiler flag, never a Cargo feature. Feature unification
// could otherwise add sockets to a library the app or a study links.
#[cfg(any(test, network_child))]
pub mod live;
#[cfg(any(test, network_child))]
mod sockets;

pub mod pool;
