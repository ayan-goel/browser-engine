//! Paired DNS messages for controlled HTTPS plans. No I/O or resolver state.

mod message;
mod response;
#[cfg(test)]
mod tests;

use std::net::Ipv4Addr;

use crate::{Get, PinnedGet, RequestError};

const A: u16 = 1;
const AAAA: u16 = 28;
const IN: u16 = 1;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    Literal,
    DuplicateId,
    Limit,
    Truncated,
    InvalidName,
    Mismatch,
    Unsupported,
    InvalidAnswer,
    TrailingData,
    Request(RequestError),
}

/// One pair per hop. Drop the pair on cancellation or a missing reply.
/// IDs correlate synthetic messages only and cannot authenticate a sender.
pub struct Queries {
    get: Get,
    a: Vec<u8>,
    aaaa: Vec<u8>,
}

impl Queries {
    pub fn new(get: Get, a_id: u16, aaaa_id: u16) -> Result<Self, Error> {
        let host = get.url().origin().host();
        // Get already requires HTTPS. Literals bypass DNS and use Get::pin
        // directly so supplied messages can never override a numeric peer.
        if is_literal(host) {
            return Err(Error::Literal);
        }
        if a_id == aaaa_id {
            return Err(Error::DuplicateId);
        }
        Ok(Self {
            a: question(host, a_id, A),
            aaaa: question(host, aaaa_id, AAAA),
            get,
        })
    }

    pub fn a(&self) -> &[u8] {
        &self.a
    }

    pub fn aaaa(&self) -> &[u8] {
        &self.aaaa
    }

    /// Consume both complete messages, preserving wire order within each family.
    pub fn pin(self, a: &[u8], aaaa: &[u8]) -> Result<PinnedGet, Error> {
        let host = self.get.url().origin().host();
        let mut ipv4 = response::parse(a, &self.a, host, A)?;
        let ipv6 = response::parse(aaaa, &self.aaaa, host, AAAA)?;
        // INVARIANT: A divergent alias path or a denied address in either
        // family invalidates the entire result before a peer becomes usable.
        if ipv4.chain != ipv6.chain {
            return Err(Error::InvalidAnswer);
        }
        ipv4.addresses.extend(ipv6.addresses);
        self.get.pin(&ipv4.addresses).map_err(Error::Request)
    }
}

pub(crate) fn is_literal(host: &str) -> bool {
    host.starts_with('[') || host.parse::<Ipv4Addr>().is_ok()
}

fn question(host: &str, id: u16, kind: u16) -> Vec<u8> {
    let mut bytes = id.to_be_bytes().to_vec();
    bytes.extend([1, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    // The origin parser bounds every ASCII label to 63 bytes and the
    // complete dotted host to 253 bytes. Encode exactly that absolute name.
    for label in host.split('.') {
        bytes.push(label.len() as u8);
        bytes.extend(label.as_bytes());
    }
    bytes.push(0);
    bytes.extend(kind.to_be_bytes());
    bytes.extend(IN.to_be_bytes());
    bytes
}
