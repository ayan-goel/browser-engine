//! One controlled HTTPS hop. A driver owns the clock, synthetic peer and
//! record boundaries. This crate neither resolves hosts nor opens sockets.
#![forbid(unsafe_code)]

use resources::PinnedGet;
use resources::broker::{Broker, BrokerError, Completion, Ticket};
use std::net::{IpAddr, SocketAddr};
use tls::{Handshake, Session};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Broker(BrokerError),
    Tls(tls::Error),
    Closed,
}

impl From<BrokerError> for Error {
    fn from(value: BrokerError) -> Self {
        Self::Broker(value)
    }
}

impl From<tls::Error> for Error {
    fn from(value: tls::Error) -> Self {
        Self::Tls(value)
    }
}

enum State {
    Handshake(Box<Handshake>),
    Reading(Box<Session>),
    AwaitEof,
    Retired,
}

#[must_use = "Finish at EOF or cancel the ticket before dropping the exchange"]
pub struct Exchange {
    ticket: Ticket,
    pinned: PinnedGet,
    state: State,
}

impl Exchange {
    pub fn start(
        broker: &mut Broker,
        ticket: Ticket,
        answers: &[IpAddr],
        root: &[u8],
    ) -> Result<(Self, Vec<u8>), Error> {
        let pinned = broker.pin(ticket, answers)?;
        // INVARIANT: The broker owns the intended origin. A supplied answer
        // can select a route, never the identity used to verify the peer.
        let name = pinned.request().url().origin().host();
        let (handshake, hello) = Handshake::start(name, root).inspect_err(|_| {
            let _ = broker.transport_failed(ticket);
        })?;
        Ok((
            Self {
                ticket,
                pinned,
                state: State::Handshake(Box::new(handshake)),
            },
            hello,
        ))
    }

    pub fn peer(&self) -> SocketAddr {
        self.pinned.peer()
    }

    /// Feed a complete TLS record. Deliver any outbound records synchronously
    /// before advancing the driver. Any error permanently ends this hop.
    pub fn receive(&mut self, broker: &mut Broker, record: &[u8]) -> Result<Vec<u8>, Error> {
        let state = std::mem::replace(&mut self.state, State::Retired);
        if matches!(state, State::Retired) {
            return Err(Error::Closed);
        }
        broker.check_pinned(self.ticket)?;
        let (next, bytes) = self.step(state, broker, record).inspect_err(|_| {
            // HTTP framing errors already retire the flight. A second
            // retirement is stale and cannot affect a replacement.
            let _ = broker.transport_failed(self.ticket);
        })?;
        self.state = next;
        Ok(bytes)
    }

    fn step(
        &self,
        state: State,
        broker: &mut Broker,
        record: &[u8],
    ) -> Result<(State, Vec<u8>), Error> {
        match state {
            State::Handshake(mut handshake) => {
                let Some(mut auth) = handshake.receive(record)? else {
                    return Ok((State::Handshake(handshake), vec![]));
                };
                // Certificate and Finished verification precede the only
                // serialization point. The 8 KiB URL fits a single record.
                let mut bytes = auth.finished;
                bytes.extend(auth.session.send(&self.pinned.serialize())?);
                Ok((State::Reading(Box::new(auth.session)), bytes))
            }
            State::Reading(mut session) => {
                if let Some(plain) = session.receive(record)? {
                    broker.push(self.ticket, &plain)?;
                    Ok((State::Reading(session), vec![]))
                } else {
                    let close = session.close()?;
                    session.eof()?;
                    Ok((State::AwaitEof, close))
                }
            }
            State::AwaitEof | State::Retired => Err(Error::Closed),
        }
    }

    pub fn eof(self, broker: &mut Broker) -> Result<Completion, Error> {
        broker.check_pinned(self.ticket)?;
        // A complete Content-Length does not authenticate transport closure.
        // Conversely, a TLS close cannot replace a missing HTTP boundary.
        if !matches!(self.state, State::AwaitEof) {
            broker.transport_failed(self.ticket)?;
            return Err(Error::Tls(tls::Error::Truncated));
        }
        Ok(broker.finish(self.ticket)?)
    }

    pub fn cancel(self, broker: &mut Broker) -> Result<(), Error> {
        broker.check_pinned(self.ticket)?;
        broker.cancel(self.ticket.request())?;
        Ok(())
    }
}
