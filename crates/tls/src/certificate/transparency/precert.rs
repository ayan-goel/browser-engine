//! Rebuild what a log signed from the certificate that was finally issued.

use super::{Failure, der::*};

mod validity;

pub(super) use validity::Lifetime;
#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
pub(in super::super) use validity::time;
#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
pub(super) use validity::{instant, number};

// 1.3.6.1.4.1.11129.2.4.2 lists receipts and .3 poisons a precertificate.
const RECEIPTS: &[u8] = &[0x2b, 0x06, 0x01, 0x04, 0x01, 0xd6, 0x79, 0x02, 0x04, 0x02];
const POISON: &[u8] = &[0x2b, 0x06, 0x01, 0x04, 0x01, 0xd6, 0x79, 0x02, 0x04, 0x03];

// The handshake allows a larger message. Real leaves are a few kilobytes,
// and this cap keeps every nested length within two octets.
const MAX_LEAF: usize = u16::MAX as usize;

pub(super) struct Precert<'a> {
    /// The TLS-encoded receipt list, still unauthenticated.
    pub receipts: &'a [u8],
    /// The TBSCertificate of RFC 6962 section 3.2.
    pub tbs: Vec<u8>,
    pub lifetime: Lifetime,
}

pub(super) fn rebuild(leaf: &[u8]) -> Result<Precert<'_>, Failure> {
    if leaf.len() > MAX_LEAF {
        return Err(Failure::Leaf);
    }
    let split = Split::read(leaf).ok_or(Failure::Leaf)?;
    let found = Embedded::find(split.extensions)?;
    // RFC 6962 removes only the receipts and the lengths that enclosed them.
    // Every other byte, including extension order, must stay as issued.
    let tbs = wrap(SEQUENCE, &[found.before, found.after])
        .and_then(|extensions| wrap(0xa3, &[&extensions]))
        .and_then(|extensions| wrap(SEQUENCE, &[split.prefix, &extensions]))
        .ok_or(Failure::Leaf)?;
    Ok(Precert {
        receipts: found.receipts,
        tbs,
        lifetime: split.lifetime,
    })
}

#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
pub(in super::super) fn leaf_extensions(leaf: &[u8]) -> Option<&[u8]> {
    (leaf.len() <= MAX_LEAF).then_some(())?;
    Some(Split::read(leaf)?.extensions)
}

struct Split<'a> {
    prefix: &'a [u8],
    lifetime: Lifetime,
    extensions: &'a [u8],
}

impl<'a> Split<'a> {
    fn read(leaf: &'a [u8]) -> Option<Self> {
        let mut outer = Der(only(leaf, SEQUENCE)?);
        let tbs = outer.optional(SEQUENCE)?;
        // webpki has already checked this algorithm and signature. Read them
        // here only to refuse trailing or missing outer fields.
        outer.optional(SEQUENCE)?;
        outer.optional(BITS)?;
        if !outer.finished() {
            return None;
        }

        let mut fields = Der(tbs);
        // Only version 3 has extensions.
        if fields.optional(0xa0)? != [INTEGER, 1, 2] {
            return None;
        }
        fields.optional(INTEGER)?;
        fields.optional(SEQUENCE)?;
        fields.optional(SEQUENCE)?;
        let lifetime = Lifetime::read(fields.optional(SEQUENCE)?)?;
        fields.optional(SEQUENCE)?;
        fields.optional(SEQUENCE)?;
        // Issuer and subject unique identifiers are obsolete but signed.
        fields.optional(0x81);
        fields.optional(0x82);
        let prefix = &tbs[..tbs.len() - fields.0.len()];
        let extensions = only(fields.0, 0xa3)?;
        Some(Self {
            prefix,
            lifetime,
            extensions: only(extensions, SEQUENCE)?,
        })
    }
}

/// The single receipt list and the extension bytes on either side of it.
struct Embedded<'a> {
    before: &'a [u8],
    receipts: &'a [u8],
    after: &'a [u8],
}

impl<'a> Embedded<'a> {
    fn find(extensions: &'a [u8]) -> Result<Self, Failure> {
        let mut entries = Der(extensions);
        let mut found = None;
        while !entries.finished() {
            let before = &extensions[..extensions.len() - entries.0.len()];
            let entry = entries.optional(SEQUENCE).ok_or(Failure::Leaf)?;
            let mut fields = Der(entry);
            match fields.optional(OID).ok_or(Failure::Leaf)? {
                // The next field must be the value. This refuses a criticality
                // flag, since RFC 6962 defines the list as noncritical.
                RECEIPTS if found.is_none() => {
                    let receipts = only(fields.0, OCTETS)
                        .and_then(|value| only(value, OCTETS))
                        .ok_or(Failure::Leaf)?;
                    found = Some(Self {
                        before,
                        receipts,
                        after: entries.0,
                    });
                }
                // Refuse a second list. A final certificate must also never
                // carry the critical poison of a precertificate.
                RECEIPTS | POISON => return Err(Failure::Leaf),
                _ => {}
            }
        }
        let found = found.ok_or(Failure::Absent)?;
        // Logs could have signed an absent or an empty extension field here.
        // A server leaf always has a subject name, so refuse, never guess.
        if found.before.is_empty() && found.after.is_empty() {
            return Err(Failure::Leaf);
        }
        Ok(found)
    }
}
