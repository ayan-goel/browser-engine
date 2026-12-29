//! A fixed security-data connection. Never exposes a session or a general
//! send operation. Only certificate maintenance uses these endpoints.
use crate::{Error, Handshake, Result, SecurityFile, Session, certificate::Identity};
use std::time::SystemTime;

impl SecurityFile {
    /// No endpoint comes from a certificate extension or a web request.
    pub fn endpoint(self) -> Result<(&'static str, &'static str)> {
        Ok(match self {
            Self::Logs => ("valid.apple.com", "/ct/log_list/current_log_list.json"),
            Self::Schema => (
                "valid.apple.com",
                "/ct/log_list/current_log_list_schema.json",
            ),
            Self::Policy => (
                "raw.githubusercontent.com",
                "/apple/apple-root-program/main/ct/ct-policy.md",
            ),
            Self::Revocations(pin) => {
                let hex: String = pin.iter().map(|byte| format!("{byte:02x}")).collect();
                match hex.as_str() {
                    "18ce6cfe7bf14e60b2e347b8dfe868cb31d02ebb3ada271569f50343b46db3a4" => {
                        ("crl.rootca3.amazontrust.com", "/rootca3.crl")
                    }
                    "332b101539fa89ca4e228719fe5287ab6869af31ab21cbf110f5dd3c5994c1c7" => {
                        ("crl.e2m01.amazontrust.com", "/e2m01.crl")
                    }
                    "f9693255933b68159d168aa9a247da1dc66e23c0620338ef7149e48f83b1ae79" => {
                        ("crl.e2m02.amazontrust.com", "/e2m02.crl")
                    }
                    "493e78eee8cca1f26e6494ed924985af3fa9e6110eaa61c3214e8d73b4047316" => {
                        ("crl.e2m03.amazontrust.com", "/e2m03.crl")
                    }
                    "d241192cce57d438986723972dd6f18b5a3a3456a708e8f273d147223ab6fa5d" => {
                        ("crl.e2m04.amazontrust.com", "/e2m04.crl")
                    }
                    _ => return Err(Error::Certificate),
                }
            }
        })
    }
}

enum State {
    Connecting(Box<Handshake>),
    Receiving(Box<Session>),
    Closed,
}

pub struct Publisher {
    file: SecurityFile,
    state: Option<State>,
    started: SystemTime,
    now: fn() -> SystemTime,
}

pub enum UpdateRecord {
    Continue,
    Send(Vec<u8>),
    Received(Vec<u8>),
    Close(Vec<u8>),
}

impl Publisher {
    /// The system bundle is a build input from the signed application.
    /// Intersect it with the reviewed set before allowing even a lookup.
    pub fn start(file: SecurityFile, roots: &[u8]) -> Result<(Self, Vec<u8>)> {
        let (host, _) = file.endpoint()?;
        let started = SystemTime::now();
        crate::Moment::check(started)?;
        let identity = Identity::publisher(host, roots)?;
        let (handshake, hello) = Handshake::with_identity(host, identity)?;
        Ok((
            Self {
                file,
                started,
                now: SystemTime::now,
                state: Some(State::Connecting(Box::new(handshake))),
            },
            hello,
        ))
    }

    /// Consume one complete record. An error leaves no way to continue.
    pub fn receive(&mut self, record: &[u8]) -> Result<UpdateRecord> {
        let state = self.state.take().ok_or(Error::Closed)?;
        let (next, effect) = match state {
            State::Connecting(mut handshake) => match handshake.receive(record)? {
                None => (State::Connecting(handshake), UpdateRecord::Continue),
                Some(mut ready) => {
                    // No publisher URL, credentials or caller headers may
                    // enter the connection before Finished verification.
                    let now = (self.now)();
                    if now < self.started {
                        return Err(Error::Clock);
                    }
                    crate::Moment::check(now)?;
                    let (host, path) = self.file.endpoint()?;
                    let get = format!(
                        "GET {path} HTTP/1.1\r\nHost: {host}\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n"
                    );
                    let mut send = ready.finished;
                    send.extend(ready.session.send(get.as_bytes())?);
                    (
                        State::Receiving(Box::new(ready.session)),
                        UpdateRecord::Send(send),
                    )
                }
            },
            State::Receiving(mut session) => match session.receive(record)? {
                Some(bytes) => (State::Receiving(session), UpdateRecord::Received(bytes)),
                None => {
                    let reply = session.close()?;
                    session.eof()?;
                    (State::Closed, UpdateRecord::Close(reply))
                }
            },
            State::Closed => return Err(Error::Closed),
        };
        self.state = Some(next);
        Ok(effect)
    }
}

#[cfg(test)]
mod endpoints {
    use super::*;
    use ring::digest::{SHA256, digest};
    #[test]
    fn only_fixed_issuer_identities_select_endpoints() {
        let root = include_bytes!("../../../tests/ct-reference/amazon-root-ca-3.der");
        let m01 = include_bytes!("../tests/issuers/e2m01.der");
        let m02 = include_bytes!("../tests/issuers/e2m02.der");
        let m03 = include_bytes!("../tests/chains/amazon/e2m03.cer");
        let m04 = include_bytes!("../tests/issuers/e2m04.der");
        for (cert, role) in [
            (root.as_slice(), "rootca3"),
            (m01.as_slice(), "e2m01"),
            (m02.as_slice(), "e2m02"),
            (m03.as_slice(), "e2m03"),
            (m04.as_slice(), "e2m04"),
        ] {
            let mut id: [u8; 32] = digest(&SHA256, cert).as_ref().try_into().unwrap();
            let (host, path) = SecurityFile::Revocations(id).endpoint().unwrap();
            assert_eq!(host, format!("crl.{role}.amazontrust.com"));
            assert_eq!(path, format!("/{role}.crl"));
            id[4] ^= 1;
            assert!(SecurityFile::Revocations(id).endpoint().is_err());
        }
    }
}

#[cfg(test)]
mod tests;
