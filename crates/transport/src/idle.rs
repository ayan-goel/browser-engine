//! A connection between two requests of one document.
use crate::{Error, Exchange, State};
use resources::Origin;
use resources::broker::{Broker, Ticket};
use std::net::SocketAddr;
use tls::Session;

/// An authenticated session at a clean HTTP boundary, without its socket.
///
/// INVARIANT: It serves only the origin whose certificate it verified, at the
/// address that was verified. Both are compared again before each request.
pub struct Idle {
    session: Box<Session>,
    origin: Origin,
    peer: SocketAddr,
}

impl Idle {
    pub fn serves(&self, origin: &Origin) -> bool {
        self.origin == *origin
    }
}

impl Exchange {
    /// Ask the server to leave the connection open. Call before `feed`.
    pub fn keep(mut self) -> Self {
        self.keep = true;
        self
    }

    pub(crate) fn request(&self) -> Vec<u8> {
        if self.keep {
            self.pinned.serialize_open()
        } else {
            self.pinned.serialize()
        }
    }

    /// Send another request over a kept connection. The broker applies its
    /// address policy to the known peer as it would to a fresh answer.
    pub fn resume(
        broker: &mut Broker,
        ticket: Ticket,
        idle: Idle,
    ) -> Result<(Self, Vec<u8>), Error> {
        let pinned = broker.pin(ticket, &[idle.peer.ip()])?;
        let same = pinned.peer() == idle.peer && idle.serves(pinned.request().url().origin());
        let mut exchange = Self {
            ticket,
            pinned,
            state: State::Retired,
            partial: Vec::new(),
            keep: true,
            unanswered: true,
        };
        let mut session = idle.session;
        let request = if same {
            session.send(&exchange.request()).map_err(Error::Tls)
        } else {
            Err(Error::Closed)
        };
        match request {
            Ok(bytes) => {
                exchange.state = State::Reading(session);
                Ok((exchange, bytes))
            }
            Err(error) => {
                let _ = broker.transport_failed(ticket);
                Err(error)
            }
        }
    }

    /// The kept connection has not answered yet, so asking again elsewhere
    /// cannot mix two answers.
    pub fn unanswered(&self) -> bool {
        self.unanswered
    }

    /// Take the session of a finished exchange for the next request.
    pub fn rest(&mut self) -> Option<Idle> {
        match std::mem::replace(&mut self.state, State::Complete) {
            State::Resting(session) => Some(Idle {
                session,
                origin: self.pinned.request().url().origin().clone(),
                peer: self.pinned.peer(),
            }),
            state => {
                self.state = state;
                None
            }
        }
    }
}
