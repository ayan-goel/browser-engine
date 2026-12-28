//! Typed security-data response, isolated from browser page delivery.
use super::take_until;
use resources::{Get, ResponseDecoder, Url};
use std::net::{IpAddr, SocketAddr};
use tls::{Error, Publisher, SecurityFile, UpdateRecord};

/// A single publisher connection. The caller must apply the ordinary
/// deadline and compare the numeric peer before sending any bytes.
pub struct Update {
    peer: SocketAddr,
    tls: Publisher,
    partial: Vec<u8>,
    response: ResponseDecoder,
    closed: bool,
    failed: bool,
    remaining: usize,
}

impl Update {
    /// The approved identity, never the name that a page requested.
    pub fn host(file: SecurityFile) -> Result<&'static str, Error> {
        Ok(file.endpoint()?.0)
    }

    pub fn start(
        file: SecurityFile,
        roots: &[u8],
        resolve: impl FnOnce(&str) -> Result<Vec<IpAddr>, Error>,
    ) -> Result<(Self, Vec<u8>), Error> {
        // A missing system bundle, invalid clock or unknown file must
        // stop before a DNS request or any socket operation.
        let (tls, hello) = Publisher::start(file, roots)?;
        let peer = select(file, &resolve(Self::host(file)?)?)?;
        Ok((
            Self {
                peer,
                tls,
                partial: Vec::new(),
                response: ResponseDecoder::security_file(),
                closed: false,
                failed: false,
                // Cover a 4 MiB body plus HTTP and TLS framing. Limit empty
                // records as well so a peer cannot keep a worker busy forever.
                remaining: 5 << 20,
            },
            hello,
        ))
    }

    pub fn peer(&self) -> SocketAddr {
        self.peer
    }

    /// Every error is terminal. Never emit a GET or close response beside
    /// unsolicited bytes in the same transport read.
    pub fn feed(&mut self, bytes: &[u8]) -> Result<Vec<u8>, Error> {
        if self.closed || self.failed {
            self.failed = true;
            return Err(Error::Closed);
        }
        self.failed = true;
        self.remaining = self
            .remaining
            .checked_sub(bytes.len())
            .ok_or(Error::Limit)?;
        let out = self.consume(bytes)?;
        self.failed = false;
        Ok(out)
    }

    fn consume(&mut self, mut bytes: &[u8]) -> Result<Vec<u8>, Error> {
        while !bytes.is_empty() {
            take_until(&mut self.partial, &mut bytes, 5);
            if self.partial.len() < 5 {
                break;
            }
            let length = tls::record_len(&self.partial)?;
            take_until(&mut self.partial, &mut bytes, length);
            if self.partial.len() < length {
                break;
            }
            let action = self.tls.receive(&self.partial)?;
            self.partial.clear();
            match action {
                UpdateRecord::Continue => (),
                UpdateRecord::Received(data) => {
                    self.response.push(&data).map_err(|_| Error::Unexpected)?;
                }
                UpdateRecord::Close(_) | UpdateRecord::Send(_) if !bytes.is_empty() => {
                    return Err(Error::Unexpected);
                }
                UpdateRecord::Close(reply) => {
                    self.closed = true;
                    return Ok(reply);
                }
                UpdateRecord::Send(data) => return Ok(data),
            }
        }
        Ok(Vec::new())
    }

    /// Both authenticated closure and exact HTTP framing must agree.
    /// The caller still has to check the file's issuer or independent pin.
    pub fn eof(self) -> Result<Vec<u8>, Error> {
        if self.failed || !self.closed || !self.partial.is_empty() {
            return Err(Error::Truncated);
        }
        self.response
            .finish()
            .map(|r| r.body)
            .map_err(|_| Error::Unexpected)
    }
}

fn select(file: SecurityFile, answers: &[IpAddr]) -> Result<SocketAddr, Error> {
    let (host, path) = file.endpoint()?;
    let url = Url::parse(&format!("https://{host}{path}")).map_err(|_| Error::Name)?;
    // Reuse the browser's complete-answer policy and numeric pin. Never
    // try another address, follow a redirect or use a system proxy.
    Get::document(url)
        .and_then(|get| get.pin(answers))
        .map(|get| get.peer())
        .map_err(|_| Error::Name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_answer_set_is_required_and_only_the_first_peer_is_selected() {
        let public = "93.184.216.34".parse().unwrap();
        let local = "::1".parse().unwrap();
        let other = "2606:4700:4700::1111".parse().unwrap();
        for bad in [&[][..], &[public, local], &[local, public]] {
            assert_eq!(select(SecurityFile::Logs, bad), Err(Error::Name));
        }
        assert_eq!(
            select(SecurityFile::Logs, &[public, other]),
            Ok(SocketAddr::new(public, 443))
        );
        assert!(Update::host(SecurityFile::Revocations([0; 32])).is_err());
        assert_eq!(
            Update::host(SecurityFile::Policy).unwrap(),
            "raw.githubusercontent.com"
        );
    }
}
