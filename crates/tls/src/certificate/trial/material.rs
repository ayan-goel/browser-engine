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

/// SHA-256 of the Amazon Root CA 3 certificate, the first of `issuers`.
pub(super) const ROOT: &str = "18ce6cfe7bf14e60b2e347b8dfe868cb31d02ebb3ada271569f50343b46db3a4";

/// SHA-256 of its sister issuers M01, M03 and M04, one of which is the second.
/// INVARIANT: ADR 258 approves the revocation lists of these alone, and a
/// filled bundle cannot name another. M02 is approved but was never seen.
pub(super) const AUTHORITIES: [&str; 3] = [
    "332b101539fa89ca4e228719fe5287ab6869af31ab21cbf110f5dd3c5994c1c7",
    "493e78eee8cca1f26e6494ed924985af3fa9e6110eaa61c3214e8d73b4047316",
    "d241192cce57d438986723972dd6f18b5a3a3456a708e8f273d147223ab6fa5d",
];

impl Material {
    /// Compares the reviewed digests. The evidence check then compares the
    /// certificate bytes with the same digests before using them.
    pub fn approved(&self) -> bool {
        let [root, authority] = self.issuers.each_ref().map(|issuer| {
            let pin = issuer.certificate_sha256.iter();
            pin.map(|byte| format!("{byte:02x}")).collect::<String>()
        });
        root == ROOT && AUTHORITIES.contains(&authority.as_str())
    }

    pub fn approved_scope(&self) -> bool {
        let hash = self.issuers[1].certificate_sha256;
        let pin: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        pin == AUTHORITIES[0]
            && self.host == "valid.rootca3.demo.amazontrust.com"
            && self.path == "/"
    }
}

/// INVARIANT: Keep this empty until the reviewed preparation gates pass.
/// ADR 301 permits signing before the separate decision to open the app.
/// Only the approved one-page build may include the owner's private files.
/// Never commit publisher bytes or treat a signed build as launch consent.
pub(super) const REVIEWED: Option<Material> = None;
