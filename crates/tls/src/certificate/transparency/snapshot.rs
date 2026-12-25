//! The reviewed log set. Ordinary builds contain its rules but no way to
//! construct one.
#![cfg_attr(
    not(any(test, all(feature = "trial-evidence", trial_evidence))),
    expect(
        dead_code,
        reason = "No reviewed log source is approved for this build."
    )
)]

use super::der::{BITS, SEQUENCE, only};
use ring::{
    digest::{SHA256, digest},
    signature,
};

const DAY: u64 = 86_400;
// ADR 238 counts seven days from the project's own verified fetch.
const MAX_AGE: u64 = 7 * DAY;
// Apple's list holds a few hundred logs across every state.
pub(super) const MAX_LOGS: usize = 512;
// An RSA key of 8,192 bits, the largest ring accepts, needs about 1,060 bytes.
const MAX_KEY: usize = 1_100;

/// Marks a log set whose source, freshness and rollback checks succeeded.
/// INVARIANT: An ordinary build has no variants. Only the trial evidence of
/// ADR 240 adds one, under a feature and a compiler flag no recipe sets.
#[derive(Clone, Copy, Debug)]
pub(in super::super) enum Verified {
    #[cfg(test)]
    Fixture,
    /// Carries a token that only the trial's complete recheck can produce.
    #[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
    Trial(super::super::trial::Checked),
}

// An ordinary build stops compiling here if the marker ever gains a value,
// since a match with no arms must cover every variant.
#[cfg(not(any(test, all(feature = "trial-evidence", trial_evidence))))]
const _: fn(Verified) -> std::convert::Infallible = |marker| match marker {};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) enum State {
    Pending,
    Qualified,
    Usable,
    Readonly,
    Retired { at_ms: u64 },
    Rejected,
}

/// One entry as transcribed by whoever verified the list.
#[derive(Clone, Copy)]
pub(in super::super) struct Entry<'a> {
    pub spki: &'a [u8],
    /// None when the operator is unknown or has changed. Crediting either
    /// name after a transfer could count one operator twice.
    pub operator: Option<u16>,
    pub state: State,
    /// Inclusive start and exclusive end, in seconds, of the certificate
    /// expiry dates this log accepts. None means the log is not sharded.
    pub expiry: Option<(u64, u64)>,
}

pub(super) struct Log {
    id: [u8; 32],
    pub key: Key,
    pub operator: Option<u16>,
    pub state: State,
    expiry: Option<(u64, u64)>,
}

pub(in super::super) struct Snapshot {
    logs: Vec<Log>,
    fetched: u64,
    // Read as a field. An ordinary build gives this type no values, so the
    // compiler reports any code after a call that returns one as unreachable.
    pub(super) verified: Verified,
}

impl Snapshot {
    /// Refuses the whole set on any bad entry. Dropping one could hide a
    /// conflicting record for a log that would otherwise be disqualified.
    pub fn new(entries: &[Entry<'_>], fetched: u64, verified: Verified) -> Option<Self> {
        if entries.is_empty() || entries.len() > MAX_LOGS {
            return None;
        }
        let mut logs: Vec<Log> = Vec::with_capacity(entries.len());
        for entry in entries {
            let log = Log::new(entry)?;
            if logs.iter().any(|known| known.id == log.id) {
                return None;
            }
            logs.push(log);
        }
        Some(Self {
            logs,
            fetched,
            verified,
        })
    }

    /// Expires at equality, matching the maintenance record and signed CRLs.
    pub(super) fn fresh(&self, now: u64) -> bool {
        now.checked_sub(self.fetched)
            .is_some_and(|age| age < MAX_AGE)
    }

    pub(super) fn find(&self, id: &[u8; 32]) -> Option<usize> {
        self.logs.iter().position(|log| log.id == *id)
    }

    pub(super) fn logs(&self) -> &[Log] {
        &self.logs
    }
}

impl Log {
    fn new(entry: &Entry<'_>) -> Option<Self> {
        if entry.spki.len() > MAX_KEY || entry.expiry.is_some_and(|(start, end)| start >= end) {
            return None;
        }
        // RFC 6962 defines the ID as this hash. Deriving it means a listed
        // ID can never be paired with somebody else's key.
        let mut id = [0; 32];
        id.copy_from_slice(digest(&SHA256, entry.spki).as_ref());
        Some(Self {
            id,
            key: Key::read(entry.spki)?,
            operator: entry.operator,
            state: entry.state,
            expiry: entry.expiry,
        })
    }

    pub(super) fn covers(&self, not_after: u64) -> bool {
        self.expiry
            .is_none_or(|(start, end)| (start..end).contains(&not_after))
    }
}

/// The two key types RFC 6962 section 2.1.4 permits.
pub(in super::super) enum Key {
    P256(Box<[u8]>),
    Rsa(Box<[u8]>),
}

// AlgorithmIdentifier contents. P-256 names its curve and RSA has a NULL.
const P256: &[u8] = &[
    0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d,
    0x03, 0x01, 0x07,
];
const RSA: &[u8] = &[
    0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00,
];

impl Key {
    pub(in super::super) fn read(spki: &[u8]) -> Option<Self> {
        let mut fields = super::der::Der(only(spki, SEQUENCE)?);
        let algorithm = fields.optional(SEQUENCE)?;
        // The leading zero says that no bits of the key are unused.
        let [0, key @ ..] = only(fields.0, BITS)? else {
            return None;
        };
        match algorithm {
            P256 if key.len() == 65 && key[0] == 4 => Some(Self::P256(key.into())),
            RSA if only(key, SEQUENCE).is_some() => Some(Self::Rsa(key.into())),
            _ => None,
        }
    }

    /// Requires SHA-256 and the scheme that belongs to this key. ring also
    /// refuses RSA keys below 2,048 bits and points off the curve.
    pub(in super::super) fn verify(&self, scheme: [u8; 2], message: &[u8], proof: &[u8]) -> bool {
        let (algorithm, key): (&dyn signature::VerificationAlgorithm, _) = match (self, scheme) {
            (Self::P256(key), [4, 3]) => (&signature::ECDSA_P256_SHA256_ASN1, key),
            (Self::Rsa(key), [4, 1]) => (&signature::RSA_PKCS1_2048_8192_SHA256, key),
            _ => return false,
        };
        signature::UnparsedPublicKey::new(algorithm, key)
            .verify(message, proof)
            .is_ok()
    }
}
