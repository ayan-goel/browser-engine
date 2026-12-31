//! One controlled HTTPS hop. A driver owns the clock, synthetic peer and
//! delivery schedule. This crate neither resolves hosts nor opens sockets.
#![forbid(unsafe_code)]

mod publisher;
pub use publisher::Update;

mod idle;
pub use idle::Idle;

use resources::PinnedGet;
use resources::broker::{Broker, BrokerError, Completion, Ticket};
use std::net::{IpAddr, SocketAddr};
use tls::{Handshake, Session, Trust};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Broker(BrokerError),
    Tls(tls::Error),
    Closed,
    /// A kept connection ended before it answered. Nothing was consumed.
    Stale,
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
    /// The complete HTTP message arrived in authenticated records.
    Complete,
    /// As above, on a connection that can carry another request.
    Resting(Box<Session>),
    AwaitEof,
    Retired,
}

#[must_use = "Finish at EOF or cancel the ticket before dropping the exchange"]
pub struct Exchange {
    ticket: Ticket,
    pinned: PinnedGet,
    state: State,
    partial: Vec<u8>,
    /// Ask the server to leave the connection open.
    keep: bool,
    /// On a kept connection until its first response byte.
    unanswered: bool,
}

impl Exchange {
    pub fn start(
        broker: &mut Broker,
        ticket: Ticket,
        answers: &[IpAddr],
        root: &[u8],
    ) -> Result<(Self, Vec<u8>), Error> {
        Self::from_answers(broker, ticket, answers, Trust::Explicit(root))
    }

    /// Accept the complete set from a system resolver. The broker applies
    /// the same address policy as it does to paired DNS messages.
    pub fn from_answers(
        broker: &mut Broker,
        ticket: Ticket,
        answers: &[IpAddr],
        trust: Trust<'_>,
    ) -> Result<(Self, Vec<u8>), Error> {
        let pinned = broker.pin(ticket, answers)?;
        Self::from_pin(broker, ticket, pinned, trust)
    }

    pub fn from_dns(
        broker: &mut Broker,
        ticket: Ticket,
        a: &[u8],
        aaaa: &[u8],
        trust: Trust<'_>,
    ) -> Result<(Self, Vec<u8>), Error> {
        let pinned = broker.resolve(ticket, a, aaaa)?;
        Self::from_pin(broker, ticket, pinned, trust)
    }

    fn from_pin(
        broker: &mut Broker,
        ticket: Ticket,
        pinned: PinnedGet,
        trust: Trust<'_>,
    ) -> Result<(Self, Vec<u8>), Error> {
        // INVARIANT: The broker owns the intended origin. A supplied answer
        // can select a route, never the identity used to verify the peer.
        let name = pinned.request().url().origin().host();
        let (handshake, hello) = Handshake::begin(name, trust).inspect_err(|_| {
            let _ = broker.transport_failed(ticket);
        })?;
        Ok((
            Self {
                ticket,
                pinned,
                partial: Vec::new(),
                state: State::Handshake(Box::new(handshake)),
                keep: false,
                unanswered: false,
            },
            hello,
        ))
    }

    pub fn peer(&self) -> SocketAddr {
        self.pinned.peer()
    }

    /// Nothing more is expected from the peer. Call `eof` without waiting
    /// for its socket, which a server may hold open, reset or close bare.
    pub fn ended(&self) -> bool {
        matches!(
            self.state,
            State::Complete | State::Resting(_) | State::AwaitEof
        )
    }

    /// Deliver returned bytes to the peer before feeding another read.
    /// A partial record cannot trigger authentication or body processing.
    pub fn feed(&mut self, broker: &mut Broker, mut input: &[u8]) -> Result<Vec<u8>, Error> {
        let result = self.consume(broker, &mut input);
        if let Err(error) = &result {
            self.state = State::Retired;
            self.partial.clear();
            // The same hop can start again on a connection of its own.
            if *error == Error::Stale {
                return result;
            }
            // HTTP errors may already have retired the ticket. Its exact hop
            // identity prevents this cleanup from touching a replacement.
            let _ = broker.transport_failed(self.ticket);
        }
        result
    }

    fn consume(&mut self, broker: &mut Broker, input: &mut &[u8]) -> Result<Vec<u8>, Error> {
        if matches!(self.state, State::Retired) {
            return Err(Error::Closed);
        }
        broker.check_pinned(self.ticket)?;
        let mut outbound = Vec::new();
        while !input.is_empty() {
            match self.state {
                State::AwaitEof => return Err(Error::Closed),
                // INVARIANT: The message ended at its own HTTP boundary.
                // Later bytes on this connection belong to no request.
                State::Complete => break,
                // Bytes that nobody asked for. Do not ask here again.
                State::Resting(_) => {
                    self.state = State::Complete;
                    break;
                }
                _ => {}
            }
            // The fixed header must pass the record ceiling before any
            // declared payload can influence the size of this buffer.
            take_until(&mut self.partial, input, 5);
            if self.partial.len() < 5 {
                break;
            }
            let size = tls::record_len(&self.partial)?;
            take_until(&mut self.partial, input, size);
            if self.partial.len() < size {
                break;
            }
            let state = std::mem::replace(&mut self.state, State::Retired);
            // The GET leaves only when this call returns. Until then a server
            // may send session tickets (RFC 8446 §4.6.1) but not a response.
            let unsent = !outbound.is_empty();
            let record = std::mem::take(&mut self.partial);
            let (next, bytes) = self.step(state, broker, &record, unsent)?;
            self.state = next;
            outbound.extend(bytes);
        }
        Ok(outbound)
    }

    fn step(
        &mut self,
        state: State,
        broker: &mut Broker,
        record: &[u8],
        unsent: bool,
    ) -> Result<(State, Vec<u8>), Error> {
        match state {
            State::Handshake(mut handshake) => {
                let Some(mut auth) = handshake.receive(record)? else {
                    return Ok((State::Handshake(handshake), vec![]));
                };
                // Certificate and Finished verification precede the only
                // serialization point. The 8 KiB URL fits a single record.
                let mut bytes = auth.finished;
                bytes.extend(auth.session.send(&self.request())?);
                Ok((State::Reading(Box::new(auth.session)), bytes))
            }
            State::Reading(mut session) => {
                let plain = session.receive(record)?;
                if unsent && plain.as_ref().is_none_or(|bytes| !bytes.is_empty()) {
                    return Err(Error::Tls(tls::Error::Unexpected));
                }
                if self.unanswered {
                    match &plain {
                        None => return Err(Error::Stale),
                        Some(bytes) => self.unanswered = bytes.is_empty(),
                    }
                }
                if let Some(plain) = plain {
                    // Even an empty span asks whether the message is done.
                    if broker.push(self.ticket, &plain)? {
                        if self.keep && broker.reusable(self.ticket)? {
                            return Ok((State::Resting(session), vec![]));
                        }
                        return Ok((State::Complete, session.close()?));
                    }
                    Ok((State::Reading(session), vec![]))
                } else {
                    let close = session.close()?;
                    session.eof()?;
                    Ok((State::AwaitEof, close))
                }
            }
            State::Complete | State::Resting(_) | State::AwaitEof | State::Retired => {
                Err(Error::Closed)
            }
        }
    }

    pub fn eof(self, broker: &mut Broker) -> Result<Completion, Error> {
        broker.check_pinned(self.ticket)?;
        // A bare EOF never ends a message. Either HTTP framing completed in
        // authenticated records, or close_notify ended the stream and the
        // decoder then decides whether that is a legal boundary.
        if !self.ended() {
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

fn take_until(buffer: &mut Vec<u8>, input: &mut &[u8], limit: usize) {
    let n = limit.saturating_sub(buffer.len()).min(input.len());
    let (chunk, rest) = input.split_at(n);
    buffer.extend_from_slice(chunk);
    *input = rest;
}
