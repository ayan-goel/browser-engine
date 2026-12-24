//! The RFC 6962 section 3.3 list. Nothing here is authenticated yet.

use super::Failure;
use crate::wire::Reader;

// Current policies need at most three. The bound limits how many public key
// operations one certificate can request, including unsupported versions.
pub(super) const MAX_RECEIPTS: usize = 16;

pub(super) struct Receipt<'a> {
    pub log_id: [u8; 32],
    pub issued_ms: u64,
    /// Some logs carry their leaf index here, and all of them sign it.
    pub extensions: &'a [u8],
    pub scheme: [u8; 2],
    pub signature: &'a [u8],
}

pub(super) fn parse(bytes: &[u8]) -> Result<Vec<Receipt<'_>>, Failure> {
    list(bytes).ok_or(Failure::List)
}

fn list(bytes: &[u8]) -> Option<Vec<Receipt<'_>>> {
    let mut outer = Reader(bytes);
    let mut entries = Reader(outer.vector().ok()?);
    outer.finish().ok()?;
    if entries.0.is_empty() {
        return None;
    }
    let mut receipts = Vec::new();
    let mut count = 0;
    while !entries.0.is_empty() {
        count += 1;
        if count > MAX_RECEIPTS {
            return None;
        }
        let entry = entries.vector().ok()?;
        // RFC 6962 frames each entry so that a client can pass over versions
        // it does not know. They earn no credit. An empty entry is an error.
        if *entry.first()? == 0 {
            receipts.push(version1(entry)?);
        }
    }
    Some(receipts)
}

fn version1(entry: &[u8]) -> Option<Receipt<'_>> {
    let mut fields = Reader(entry);
    fields.take(1).ok()?;
    let receipt = Receipt {
        log_id: fields.take(32).ok()?.try_into().ok()?,
        issued_ms: u64::from_be_bytes(fields.take(8).ok()?.try_into().ok()?),
        extensions: fields.vector().ok()?,
        scheme: fields.take(2).ok()?.try_into().ok()?,
        signature: fields.vector().ok()?,
    };
    fields.finish().ok()?;
    (!receipt.signature.is_empty()).then_some(receipt)
}

impl Receipt<'_> {
    /// The digitally-signed input for an embedded receipt, section 3.2.
    pub fn signed(&self, issuer: &[u8], tbs: &[u8]) -> Vec<u8> {
        // Both lengths came from checked 16-bit fields, so neither prefix
        // can truncate. The issuer hash is always one SHA-256 digest.
        let tbs_len = (tbs.len() as u32).to_be_bytes();
        let extra_len = (self.extensions.len() as u16).to_be_bytes();
        [
            // Version 1, certificate_timestamp.
            &[0, 0][..],
            &self.issued_ms.to_be_bytes(),
            // LogEntryType precert_entry. An x509_entry receipt covers the
            // final certificate and can never validate here.
            &[0, 1],
            issuer,
            &tbs_len[1..],
            tbs,
            &extra_len,
            self.extensions,
        ]
        .concat()
    }
}
