//! The signed fields of one full revocation list. webpki answers whether a
//! certificate is revoked but discards the issue time and the number.

use super::super::transparency::{
    der::{BITS, Der, INTEGER, OCTETS, OID, SEQUENCE, only},
    time,
};
use super::{Refusal, scope};
use webpki::{CertRevocationList, EndEntityCert, OwnedCertRevocationList};

#[cfg(test)]
mod tests;

// The same bound as the maintenance tool that stages these lists.
const MAX_BYTES: usize = 4 * 1024 * 1024;

const IDP: &[u8] = &[0x55, 0x1d, 0x1c];
const NUMBER: &[u8] = &[0x55, 0x1d, 0x14];
const KEY_ID: &[u8] = &[0x55, 0x1d, 0x23];

pub(in crate::certificate) struct Status {
    pub issued: u64,
    pub expires: u64,
    /// Padded on the left, so an ordinary comparison orders two numbers.
    pub number: [u8; 20],
    pub list: CertRevocationList<'static>,
}

impl Status {
    pub fn fresh(&self, fetched: u64, now: u64) -> Result<(), Refusal> {
        // A recent fetch cannot extend the issuer's signed lifetime, and
        // neither deadline includes its final second.
        if now < self.issued
            || now >= self.expires
            || now.checked_sub(fetched).is_none_or(|age| age >= 86_400)
        {
            return Err(Refusal::Issued);
        }
        Ok(())
    }
}

struct Signed<'a> {
    point: Option<&'a [u8]>,
    issuer: &'a [u8],
    issued: u64,
    expires: u64,
    number: [u8; 20],
}

#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
pub(in crate::certificate) fn read(
    der: &[u8],
    issuer: &EndEntityCert<'_>,
) -> Result<Status, Refusal> {
    // The retired trial still accepts only its original signing profile.
    let status = verify(der, issuer, &[webpki::ring::ECDSA_P256_SHA256])?;
    if let Some(point) = status.list.issuing_distribution_point() {
        if scope::issuing(point) != Some(scope::M01) {
            return Err(Refusal::Scope);
        }
    }
    Ok(status)
}

pub(in crate::certificate) fn browser(
    der: &[u8],
    issuer: &EndEntityCert<'_>,
) -> Result<Status, Refusal> {
    verify(der, issuer, crate::certificate::admission::PATH_ALGORITHMS)
}

fn verify(
    der: &[u8],
    issuer: &EndEntityCert<'_>,
    allowed: &[&dyn rustls_pki_types::SignatureVerificationAlgorithm],
) -> Result<Status, Refusal> {
    if der.len() > MAX_BYTES {
        return Err(Refusal::Status);
    }
    let proof = Proof::parse(der).ok_or(Refusal::Status)?;
    // Compare complete DER identifiers, including PSS parameters. Let
    // webpki enforce the corresponding public key type and signature.
    let algorithm = allowed
        .iter()
        .find(|alg| alg.signature_alg_id().as_ref() == proof.algorithm)
        .ok_or(Refusal::Status)?;
    issuer
        .verify_signature(*algorithm, proof.signed, proof.signature)
        .map_err(|_| Refusal::Signature)?;
    let fields = Signed::read(proof.signed, proof.algorithm).ok_or(Refusal::Status)?;
    if fields.issuer != issuer.subject() {
        return Err(Refusal::Scope);
    }
    // Reading every entry now refuses a malformed one before it is needed.
    let list: CertRevocationList<'static> = OwnedCertRevocationList::from_der(der)
        .map_err(|_| Refusal::Status)?
        .into();
    // Both readers must retain exactly the same signed scope. A future
    // dependency change must not silently turn it into issuer-wide status.
    if list.issuing_distribution_point() != fields.point {
        return Err(Refusal::Scope);
    }
    Ok(Status {
        issued: fields.issued,
        expires: fields.expires,
        number: fields.number,
        list,
    })
}

struct Proof<'a> {
    signed: &'a [u8],
    algorithm: &'a [u8],
    signature: &'a [u8],
}

impl<'a> Proof<'a> {
    fn parse(der: &'a [u8]) -> Option<Self> {
        let body = only(der, SEQUENCE)?;
        let mut outer = Der(body);
        outer.optional(SEQUENCE)?;
        let signed = &body[..body.len() - outer.0.len()];
        let algorithm = outer.optional(SEQUENCE)?;
        let [0, signature @ ..] = only(outer.0, BITS)? else {
            return None;
        };
        Some(Self {
            signed,
            algorithm,
            signature,
        })
    }
}

#[cfg(test)]
pub(in crate::certificate) fn split(der: &[u8]) -> Option<(&[u8], &[u8])> {
    let proof = Proof::parse(der)?;
    (proof.algorithm == webpki::ring::ECDSA_P256_SHA256.signature_alg_id().as_ref())
        .then_some((proof.signed, proof.signature))
}

impl<'a> Signed<'a> {
    fn read(signed: &'a [u8], algorithm: &[u8]) -> Option<Self> {
        let mut fields = Der(only(signed, SEQUENCE)?);
        // Version 2, the only one with extensions.
        if fields.optional(INTEGER)? != [1] || fields.optional(SEQUENCE)? != algorithm {
            return None;
        }
        let issuer = fields.optional(SEQUENCE)?;
        let issued = time(&mut fields)?;
        let expires = time(&mut fields)?;
        // webpki reads the entries. This only steps over them.
        fields.optional(SEQUENCE);
        let (number, point) = extensions(only(only(fields.0, 0xa0)?, SEQUENCE)?)?;
        Some(Self {
            point,
            issuer,
            issued,
            expires,
            number,
        })
    }
}

/// INVARIANT: A scoped list is never blanket issuer evidence. Require
/// the one reviewed critical IDP shape and retain it for webpki and
/// the separate leaf check. No delta or other extension is accepted.
fn extensions(body: &[u8]) -> Option<([u8; 20], Option<&[u8]>)> {
    let mut entries = Der(body);
    let (mut number, mut key_id, mut point) = (None, false, None);
    while !entries.finished() {
        let mut fields = Der(entries.optional(SEQUENCE)?);
        let kind = fields.optional(OID)?;
        if kind == IDP {
            if point.is_some() || fields.optional(1)? != [0xff] {
                return None;
            }
            let encoded = only(fields.0, OCTETS)?;
            scope::issuing(encoded)?;
            point = Some(encoded);
            continue;
        }
        let value = only(fields.0, OCTETS)?;
        match kind {
            NUMBER if number.is_none() => number = Some(padded(only(value, INTEGER)?)?),
            // The signature above already identifies the key.
            KEY_ID if !key_id => key_id = true,
            _ => return None,
        }
    }
    Some((number.filter(|_| key_id)?, point))
}

fn padded(digits: &[u8]) -> Option<[u8; 20]> {
    // RFC 5280 allows 20 octets including the sign. Refuse a negative value
    // and any longer spelling of the same one.
    match digits {
        [] | [0x80..=0xff, ..] | [0, 0..=0x7f, ..] => return None,
        _ => {}
    }
    let mut number = [0; 20];
    let start = number.len().checked_sub(digits.len())?;
    number[start..].copy_from_slice(digits);
    Some(number)
}
