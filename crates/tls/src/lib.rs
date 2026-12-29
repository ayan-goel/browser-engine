#![forbid(unsafe_code)]

//! Offline TLS 1.3 protocol for controlled byte streams.

mod certificate;
mod handshake;
mod hello;
mod keys;
mod publisher;
mod record;
mod session;
mod tickets;
mod wire;

#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
pub use certificate::Trial;
pub use certificate::{BrowserTrust, Moment, SecurityFile, SecurityState, Trust};
pub use certificate::{RevocationFile, RevocationManifest, verify_security_content};
pub use handshake::{Authenticated, Handshake};
pub use publisher::{Publisher, UpdateRecord};
pub use session::Session;

type Result<T> = std::result::Result<T, Error>;

impl From<ring::error::Unspecified> for Error {
    fn from(_: ring::error::Unspecified) -> Self {
        Self::Protection
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Length,
    Unexpected,
    Negotiation,
    Protection,
    Certificate,
    /// The clock is implausible or the compiled root review has expired.
    Clock,
    Name,
    Signature,
    Finished,
    Limit,
    Closed,
    Truncated,
}

const MAX_FRAGMENT: usize = 1 << 14;

/// Returns the total bytes needed for the first record, including its header.
/// Framing alone authenticates nothing. Require the complete record before use.
pub fn record_len(bytes: &[u8]) -> Result<usize> {
    // RFC 8446 §5.1 ignores the legacy version. Protected headers are AAD.
    let [kind, _, _, hi, lo, ..] = *bytes else {
        return Err(Error::Length);
    };
    let len = usize::from(u16::from_be_bytes([hi, lo]));
    let valid = match kind {
        20 => len == 1,
        22 => (1..=MAX_FRAGMENT).contains(&len),
        // The inner type and fixed GCM tag cost 17 bytes even for empty data.
        23 => (17..=MAX_FRAGMENT + 17).contains(&len),
        _ => return Err(Error::Unexpected),
    };
    valid.then_some(len + 5).ok_or(Error::Length)
}
