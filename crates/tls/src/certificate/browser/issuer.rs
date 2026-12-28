use super::{Refusal, fingerprint};
use crate::certificate::signed::crl;
use crate::{Error, Result};
use rustls_pki_types::{CertificateDer, TrustAnchor};
use webpki::EndEntityCert;

// The named list parser currently recognizes only this direct issuer.
const M01: [u8; 32] = [
    0x33, 0x2b, 0x10, 0x15, 0x39, 0xfa, 0x89, 0xca, 0x4e, 0x22, 0x87, 0x19, 0xfe, 0x52, 0x87, 0xab,
    0x68, 0x69, 0xaf, 0x31, 0xab, 0x21, 0xcb, 0xf1, 0x10, 0xf5, 0xdd, 0x3c, 0x59, 0x94, 0xc1, 0xc7,
];

/// An entry from the broker's private maintenance store. The timestamps,
/// digests and highest retained list numbers come from the trusted receipt.
/// INVARIANT: Never accept this input via a page, renderer or peer certificate.
#[derive(Clone, Copy)]
pub struct IssuerRecord<'a> {
    pub certificate: &'a [u8],
    pub certificate_sha256: [u8; 32],
    pub list: &'a [u8],
    pub list_sha256: [u8; 32],
    pub fetched: u64,
    pub floor: [u8; 20],
}

pub(super) struct Issuer {
    pub(super) fingerprint: [u8; 32],
    pub(super) identity: TrustAnchor<'static>,
    pub(super) status: crl::Status,
    pub(super) fetched: u64,
}

impl Issuer {
    pub(super) fn set(records: &[IssuerRecord<'_>]) -> Result<Vec<Self>> {
        let mut issuers: Vec<Issuer> = Vec::new();
        let mut remaining = super::MAX_LIST_BYTES;
        for record in records {
            remaining = remaining
                .checked_sub(record.list.len())
                .ok_or(Error::Limit)?;
            let issuer = Issuer::read(record).map_err(|_| Error::Certificate)?;
            // webpki uses the first matching list. Ambiguous names must never
            // let input order determine whether a revocation takes effect.
            if issuers
                .iter()
                .any(|other| other.status.list.issuer() == issuer.status.list.issuer())
            {
                return Err(Error::Certificate);
            }
            issuers.push(issuer);
        }
        Ok(issuers)
    }

    pub(super) fn read(input: &IssuerRecord<'_>) -> std::result::Result<Self, Refusal> {
        if input.certificate.len() > u16::MAX as usize
            || input.list.len() > 4 << 20
            || fingerprint(input.certificate) != input.certificate_sha256
            || fingerprint(input.list) != input.list_sha256
        {
            return Err(Refusal::Changed);
        }
        let der = CertificateDer::from(input.certificate);
        let cert = EndEntityCert::try_from(&der).map_err(|_| Refusal::Status)?;
        let status = crl::browser(input.list, &cert)?;
        if status.number < input.floor {
            return Err(Refusal::Number);
        }
        if status.list.issuing_distribution_point().is_some() && input.certificate_sha256 != M01 {
            return Err(Refusal::Scope);
        }
        // This identity is compared with the selected path only. The root
        // store remains the independently filtered Mozilla set.
        let identity = webpki::anchor_from_trusted_cert(&der)
            .map_err(|_| Refusal::Status)?
            .to_owned();
        Ok(Self {
            fingerprint: input.certificate_sha256,
            identity,
            status,
            fetched: input.fetched,
        })
    }

    /// RFC 5280 list numbers and signed issue dates cannot go backward.
    /// Equal numbers must mean the very same signed list.
    pub(super) fn succeeds(&self, previous: &Self, old: [u8; 32], next: [u8; 32]) -> bool {
        self.status.issued >= previous.status.issued
            && self.status.number >= previous.status.number
            && (self.status.number != previous.status.number || old == next)
    }

    pub(super) fn scoped(&self) -> bool {
        self.status.list.issuing_distribution_point().is_some()
    }
}
