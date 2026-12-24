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
    /// The highest number seen from this issuer, padded on the left.
    pub floor: [u8; 20],
}

/// INVARIANT: Stays `None` until Ayan gives the final go for one page and one
/// build (item 27 of docs/first-load.md). Even a build with both switches
/// refuses to start without it. Never commit the publishers' bytes: include
/// them from the private directory and commit only the digests.
pub(super) const REVIEWED: Option<Material> = None;
