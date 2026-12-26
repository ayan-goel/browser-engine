//! What a person reviews and compiles in for the one approved load.

use super::super::transparency::list::Revision;

/// A person's reviewed bundle for one page on one day. The digests are
/// typed from the maintenance receipt, separately from the bytes.
#[derive(Clone, Copy)]
pub(super) struct Material {
    /// The only DNS name this evidence can authenticate.
    pub host: &'static str,
    /// The only document path, starting with a slash and without a query.
    pub path: &'static str,
    pub logs: Logs,
    /// The root's record, then the record of the authority under it that
    /// issued the leaf. No other path is covered.
    pub issuers: [Issuer; 2],
}

#[derive(Clone, Copy)]
pub(super) struct Logs {
    pub bytes: &'static [u8],
    pub sha256: [u8; 32],
    /// The Unix second before our own verified request began (ADR 238).
    pub fetched: u64,
    /// The highest versions held in any earlier verified set.
    pub floor: Revision,
}

#[derive(Clone, Copy)]
pub(super) struct Issuer {
    pub certificate: &'static [u8],
    pub certificate_sha256: [u8; 32],
    pub list: &'static [u8],
    pub list_sha256: [u8; 32],
    /// The Unix second before our own verified request began (ADR 258).
    pub fetched: u64,
    /// The highest number seen from this issuer, padded on the left.
    pub floor: [u8; 20],
}

/// SHA-256 of the Amazon Root CA 3 and Amazon ECDSA 256 M04 certificates, in
/// the order of `Material::issuers`. INVARIANT: ADR 241 approves a revocation
/// source for these two alone, and a filled bundle cannot name another.
pub(super) const APPROVED: [&str; 2] = [
    "18ce6cfe7bf14e60b2e347b8dfe868cb31d02ebb3ada271569f50343b46db3a4",
    "d241192cce57d438986723972dd6f18b5a3a3456a708e8f273d147223ab6fa5d",
];

impl Material {
    /// Compares the reviewed digests. The evidence check then compares the
    /// certificate bytes with the same digests before using them.
    pub fn approved(&self) -> bool {
        self.issuers.iter().zip(APPROVED).all(|(issuer, pin)| {
            let hex: String = issuer
                .certificate_sha256
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            hex == pin
        })
    }
}

/// INVARIANT: Stays `None` until Ayan gives the final go for one page and one
/// build (item 27 of docs/first-load.md). Even a build with both switches
/// refuses to start without it. Never commit the publishers' bytes: include
/// them from the private directory and commit only the digests.
pub(super) const REVIEWED: Option<Material> = None;
