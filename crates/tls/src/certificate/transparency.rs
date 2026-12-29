//! Embedded certificate transparency evidence for one verified path (ADR 239).
//!
//! This can only veto a path that webpki already accepted. It owns parsing and
//! precertificate reconstruction. ring performs every signature check.

use super::Moment;
use ring::digest::{SHA256, digest};
use rustls_pki_types::SubjectPublicKeyInfoDer;
use webpki::EndEntityCert;

pub(super) mod der;
pub(super) mod list;
mod policy;
mod precert;
mod receipts;
mod snapshot;

pub(super) use precert::{leaf_extensions, time};
#[cfg(test)]
pub(super) use snapshot::Key;
pub(super) use snapshot::Snapshot;
pub(super) use snapshot::Verified;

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

/// Retain exactly the signed inputs needed for local coverage checks.
/// The serial borrows the selected leaf so the proof cannot outlive it.
pub(super) struct Evidence<'a> {
    _verified: Verified,
    _issuer: ring::digest::Digest,
    _serial: &'a [u8],
    _timestamps: Vec<([u8; 32], u64)>,
}

impl std::fmt::Debug for Evidence<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Certificate identifiers can reveal the site in diagnostic logs.
        f.debug_struct("Evidence").finish_non_exhaustive()
    }
}

/// INVARIANT: Both arguments come from the same path selected by webpki.
/// Substituting another issuer would invalidate the signed precertificate.
pub(super) fn verify<'a>(
    cert: &'a EndEntityCert<'_>,
    issuer: &SubjectPublicKeyInfoDer<'_>,
    snapshot: &Snapshot,
    at: Moment,
) -> Result<Evidence<'a>, Failure> {
    verified_at(cert, issuer, snapshot, at.unix().as_secs())
}

fn verified_at<'a>(
    cert: &'a EndEntityCert<'_>,
    issuer: &SubjectPublicKeyInfoDer<'_>,
    snapshot: &Snapshot,
    now: u64,
) -> Result<Evidence<'a>, Failure> {
    if !snapshot.fresh(now) {
        return Err(Failure::Stale);
    }
    let leaf = cert.der();
    let precert = precert::rebuild(leaf.as_ref())?;
    let issuer = digest(&SHA256, issuer.as_ref());
    let counted = authenticate(&precert, issuer.as_ref(), snapshot, now)?;
    policy::admit(
        snapshot.logs(),
        counted.iter().map(|&(index, _)| index),
        precert.lifetime,
    )?;

    // Use the same log set and signed millisecond values. A second parse
    // here could reintroduce receipts excluded during authentication.
    Ok(Evidence {
        _verified: snapshot.verified(),
        _issuer: issuer,
        _serial: cert.serial(),
        _timestamps: counted
            .into_iter()
            .map(|(idx, ms)| (snapshot.logs()[idx].id, ms))
            .collect(),
    })
}

#[cfg(test)]
fn check(
    leaf: &[u8],
    issuer: &SubjectPublicKeyInfoDer<'_>,
    snapshot: &Snapshot,
    now: u64,
) -> Result<(), Failure> {
    let der = rustls_pki_types::CertificateDer::from(leaf);
    let cert = EndEntityCert::try_from(&der).map_err(|_| Failure::Leaf)?;
    verified_at(&cert, issuer, snapshot, now).map(|_| ())
}

/// Keep at most one authenticated timestamp per eligible log.
fn authenticate(
    precert: &precert::Precert<'_>,
    issuer: &[u8],
    snapshot: &Snapshot,
    now: u64,
) -> Result<Vec<(usize, u64)>, Failure> {
    let mut counted = Vec::new();
    for receipt in receipts::parse(precert.receipts)? {
        let Some(index) = snapshot.find(&receipt.log_id) else {
            continue;
        };
        let log = &snapshot.logs()[index];
        // A repeated log adds nothing. Skipping it also avoids a second
        // public key operation chosen by the peer.
        if log.operator.is_none()
            || counted.iter().any(|&(id, _)| id == index)
            || !log.covers(precert.lifetime.not_after)
            || !policy::eligible(log.state, receipt.issued_ms, now)
        {
            continue;
        }
        let signed = receipt.signed(issuer, &precert.tbs);
        if log.key.verify(receipt.scheme, &signed, receipt.signature) {
            counted.push((index, receipt.issued_ms));
        }
    }
    Ok(counted)
}

#[cfg(test)]
pub(super) mod tests;
