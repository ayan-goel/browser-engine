use crate::{
    Error, Result, Session,
    certificate::{self, Identity, Trust},
    hello,
    keys::Secret,
    record::{self, Traffic},
    wire,
};
use ring::{agreement, digest};
use rustls_pki_types::CertificateDer;

/// Feed one complete record at a time. Dropping this value cancels the exchange.
pub struct Handshake(Option<Flight>);

/// Only returned after the server has proved identity and key possession.
pub struct Authenticated {
    /// Send this record before any application record.
    pub finished: Vec<u8>,
    pub session: Session,
}

struct Flight {
    identity: Identity,
    transcript: digest::Context,
    pending: Vec<u8>,
    records_left: usize,
    bytes_left: usize,
    phase: Phase,
}

enum Phase {
    Hello(Option<agreement::EphemeralPrivateKey>),
    Protected(Box<Protected>),
}

struct Protected {
    reader: Traffic,
    server: Secret,
    client: Secret,
    master: Secret,
    expect: Expect,
}

enum Expect {
    Extensions,
    Certificate,
    Verify(CertificateDer<'static>),
    Finished,
}

impl Handshake {
    /// The trusted caller supplies the intended DNS name and a DER trust
    /// anchor independently of the peer. Send the returned ClientHello first.
    pub fn start(name: &str, root_der: &[u8]) -> Result<(Self, Vec<u8>)> {
        Self::begin(name, Trust::Explicit(root_der))
    }

    /// Use the reviewed Mozilla subset, excluding roots with issuance cutoffs.
    /// No operating system trust store or private fallback is consulted.
    pub fn start_with_mozilla_roots(name: &str) -> Result<(Self, Vec<u8>)> {
        Self::begin(name, Trust::Mozilla)
    }

    /// The transport chooses one source for the entire pinned exchange.
    pub fn begin(name: &str, trust: Trust<'_>) -> Result<(Self, Vec<u8>)> {
        Self::with_identity(name, Identity::new(name, trust)?)
    }

    pub(crate) fn with_identity(name: &str, identity: Identity) -> Result<(Self, Vec<u8>)> {
        let (private, message) = hello::client(name)?;
        let mut transcript = digest::Context::new(&digest::SHA256);
        transcript.update(&message);
        let flight = Flight {
            identity,
            transcript,
            pending: Vec::new(),
            records_left: 256,
            bytes_left: 128 * 1024,
            phase: Phase::Hello(Some(private)),
        };
        Ok((Self(Some(flight)), record::plaintext(&message)?))
    }

    /// None means another record is needed. Errors and success are terminal.
    pub fn receive(&mut self, record: &[u8]) -> Result<Option<Authenticated>> {
        // INVARIANT: Restore the state only on valid progress. Any parse or
        // authentication failure drops all keys and buffered fragments.
        let mut flight = self.0.take().ok_or(Error::Closed)?;
        let result = flight.receive(record)?;
        if result.is_none() {
            self.0 = Some(flight);
        }
        Ok(result)
    }
}

impl Flight {
    fn receive(&mut self, bytes: &[u8]) -> Result<Option<Authenticated>> {
        // Count compatibility records too so they cannot prolong a flight indefinitely.
        self.records_left = self.records_left.checked_sub(1).ok_or(Error::Limit)?;
        record::check(bytes)?;
        if bytes[0] == 20 && bytes[5..] == [1] && self.pending.is_empty() {
            return Ok(None);
        }
        let fragment = match &mut self.phase {
            Phase::Hello(_) if bytes[0] == 22 => bytes[5..].to_vec(),
            Phase::Hello(_) => return Err(Error::Unexpected),
            Phase::Protected(state) => {
                let (kind, data) = state.reader.open(bytes)?;
                if kind != 22 || data.is_empty() {
                    return Err(Error::Unexpected);
                }
                data
            }
        };
        self.bytes_left = self
            .bytes_left
            .checked_sub(fragment.len())
            .ok_or(Error::Limit)?;
        self.pending.extend(fragment);
        while self.pending.len() >= 4 {
            let len = 4 + wire::length24(&self.pending[1..4]);
            if len > self.pending.len() + self.bytes_left {
                return Err(Error::Limit);
            }
            if len > self.pending.len() {
                break;
            }
            let (message, trailing) = self.pending.split_at(len);
            // A record cannot straddle a switch to handshake or application keys.
            if matches!(message[0], 2 | 20) && !trailing.is_empty() {
                return Err(Error::Unexpected);
            }
            let before = self.transcript.clone().finish();
            self.transcript.update(message);
            let body = &message[4..];
            match &mut self.phase {
                Phase::Hello(private) if message[0] == 2 => {
                    let peer = hello::server(body)?;
                    let private = private.take().ok_or(Error::Closed)?;
                    let hash = self.transcript.clone().finish();
                    let state = Protected::new(private, peer, &hash)?;
                    self.phase = Phase::Protected(Box::new(state));
                }
                Phase::Hello(_) => return Err(Error::Unexpected),
                Phase::Protected(state) => match (&state.expect, message[0]) {
                    (Expect::Extensions, 8) => {
                        hello::encrypted(body)?;
                        state.expect = Expect::Certificate;
                    }
                    (Expect::Certificate, 11) => {
                        state.expect = Expect::Verify(self.identity.validate(body)?);
                    }
                    (Expect::Verify(leaf), 15) => {
                        certificate::verify(leaf, &before, body)?;
                        state.expect = Expect::Finished;
                    }
                    (Expect::Finished, 20) => {
                        state.server.verify(&before, body)?;
                        let hash = self.transcript.clone().finish();
                        return Ok(Some(state.authenticate(&hash)?));
                    }
                    _ => return Err(Error::Unexpected),
                },
            }
            self.pending.drain(..len);
        }
        Ok(None)
    }
}

impl Protected {
    fn new(
        private: agreement::EphemeralPrivateKey,
        peer: &[u8],
        hash: &digest::Digest,
    ) -> Result<Self> {
        let handshake = Secret::handshake(private, peer)?;
        let server = handshake.derive(b"s hs traffic", hash)?;
        Ok(Self {
            reader: server.traffic()?,
            server,
            client: handshake.derive(b"c hs traffic", hash)?,
            master: handshake.master()?,
            expect: Expect::Extensions,
        })
    }

    fn authenticate(&self, hash: &digest::Digest) -> Result<Authenticated> {
        let tag = self.client.sign(hash)?;
        let finished = self
            .client
            .traffic()?
            .seal(22, &wire::message(20, tag.as_ref())?)?;
        // Both application secrets bind through server Finished, excluding
        // client Finished. New traffic contexts restart each counter at zero.
        let session = Session::new(
            self.master.derive(b"s ap traffic", hash)?.traffic()?,
            self.master.derive(b"c ap traffic", hash)?.traffic()?,
        );
        Ok(Authenticated { finished, session })
    }
}

#[cfg(test)]
mod admission;
