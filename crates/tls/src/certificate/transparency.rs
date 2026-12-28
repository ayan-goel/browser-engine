//! Embedded certificate transparency evidence for one verified path (ADR 239).
//!
//! This can only veto a path that webpki already accepted. It owns parsing and
//! precertificate reconstruction. ring performs every signature check.

use super::Moment;
use ring::digest::{SHA256, digest};
use rustls_pki_types::SubjectPublicKeyInfoDer;

pub(super) mod der;
#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
pub(super) mod list;
mod policy;
mod precert;
mod receipts;
mod snapshot;

pub(super) use snapshot::Snapshot;
#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
pub(super) use snapshot::Verified;
#[cfg(not(any(test, all(feature = "trial-evidence", trial_evidence))))]
use snapshot::Verified;
#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
pub(super) use {
    precert::{leaf_extensions, time},
    snapshot::Key,
};

/// Every cause ends the public handshake with the same certificate failure.
/// The distinctions exist so tests can prove which rule refused an input.
#[derive(Debug, PartialEq)]
pub(super) enum Failure {
    /// The log set was fetched in the future or at least seven days ago.
    Stale,
    /// The leaf is oversized or outside the DER subset we can reconstruct.
    Leaf,
    /// The leaf carries no embedded receipts.
    Absent,
    /// The receipt list is malformed or exceeds its count.
    List,
    Lifetime,
    TooFewLogs,
    NoCurrentLog,
    OneOperator,
}

/// Proof that one leaf and issuer met the embedded policy at one moment.
/// INVARIANT: The snapshot's marker has no values in an ordinary build, so
/// neither this proof nor a public session can exist there.
#[derive(Debug)]
#[cfg_attr(test, expect(dead_code, reason = "Holding the marker is the proof."))]
pub(super) struct Evidence(Verified);

/// The caller passes the exact leaf and issuer key from the path that webpki
/// selected at `at`. Substituting another issuer here would let a receipt for
/// a different certificate authority count.
pub(super) fn verify(
    leaf: &[u8],
    issuer: &SubjectPublicKeyInfoDer<'_>,
    snapshot: &Snapshot,
    at: Moment,
) -> Result<Evidence, Failure> {
    check(leaf, issuer, snapshot, at.unix().as_secs())?;
    Ok(Evidence(snapshot.verified()))
}

fn check(
    leaf: &[u8],
    issuer: &SubjectPublicKeyInfoDer<'_>,
    snapshot: &Snapshot,
    now: u64,
) -> Result<(), Failure> {
    // Refuse an unusable log set before spending work on peer bytes.
    if !snapshot.fresh(now) {
        return Err(Failure::Stale);
    }
    let precert = precert::rebuild(leaf)?;
    let counted = authenticate(&precert, issuer, snapshot, now)?;
    policy::admit(snapshot.logs(), &counted, precert.lifetime)
}

/// Returns the position of each distinct log with an eligible, valid receipt.
fn authenticate(
    precert: &precert::Precert<'_>,
    issuer: &SubjectPublicKeyInfoDer<'_>,
    snapshot: &Snapshot,
    now: u64,
) -> Result<Vec<usize>, Failure> {
    let issuer = digest(&SHA256, issuer.as_ref());
    let mut counted = Vec::new();
    for receipt in receipts::parse(precert.receipts)? {
        let Some(index) = snapshot.find(&receipt.log_id) else {
            continue;
        };
        let log = &snapshot.logs()[index];
        // A repeated log adds nothing. Skipping it also avoids a second
        // public key operation chosen by the peer.
        if counted.contains(&index)
            || !log.covers(precert.lifetime.not_after)
            || !policy::eligible(log.state, receipt.issued_ms, now)
        {
            continue;
        }
        let signed = receipt.signed(issuer.as_ref(), &precert.tbs);
        if log.key.verify(receipt.scheme, &signed, receipt.signature) {
            counted.push(index);
        }
    }
    Ok(counted)
}

#[cfg(test)]
pub(super) mod tests;
