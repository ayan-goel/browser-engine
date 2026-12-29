//! Mozilla Remote Settings content signatures. Verification authenticates
//! the given bytes only. It grants no trust to certificates on a web page.
use super::{
    admission::PATH_ALGORITHMS,
    transparency::der::{BITS, Der, SEQUENCE, only},
};
use crate::{Error, Result};
use ring::{
    digest::{SHA256, digest},
    signature,
};
use rustls_pki_types::{CertificateDer, DnsName, ServerName, UnixTime, alg_id};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use webpki::{EndEntityCert, KeyUsage};

mod manifest;
pub use manifest::{Attachment, Manifest};

#[cfg(test)]
mod tests;

// The production security-state signer and root from Mozilla application-services.
// They are independent of the system TLS roots and the downloaded collection.
const SECURITY_SIGNER: &str = "onecrl.content-signature.mozilla.org";
const PRODUCTION_ROOT: [u8; 32] = [
    0xc8, 0xa8, 0x0e, 0x9a, 0xfa, 0xef, 0x4e, 0x21, 0x9b, 0x6f, 0xb5, 0xd7, 0xa7, 0x1d, 0x0f, 0x10,
    0x12, 0x23, 0xba, 0xc5, 0x00, 0x1a, 0xc2, 0x8f, 0x9b, 0x0d, 0x43, 0xdc, 0x59, 0xa1, 0x06, 0xdb,
];
// id-kp-codeSigning, RFC 5280 section 4.2.1.12.
const CODE_SIGNING: &[u8] = &[0x2b, 6, 1, 5, 5, 7, 3, 3];

/// Verify the canonical collection payload and the raw 96-byte signature.
/// The three DER certificates are the signer, intermediate and root.
/// A caller must independently validate the collection name, freshness,
/// attachments and every update before consulting any filter.
pub fn verify_security_content(body: &[u8], proof: &[u8], chain: [&[u8]; 3]) -> Result<()> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Clock)?;
    verify(
        body,
        proof,
        chain,
        SECURITY_SIGNER,
        PRODUCTION_ROOT,
        time.as_secs(),
    )
}

fn verify(
    body: &[u8],
    proof: &[u8],
    chain: [&[u8]; 3],
    signer: &str,
    root: [u8; 32],
    when: u64,
) -> Result<()> {
    // Bound untrusted metadata before parsing or allocating signed input.
    if body.is_empty()
        || body.len() > 4 << 20
        || proof.len() != 96
        || chain
            .iter()
            .any(|cert| cert.is_empty() || cert.len() > 65535)
    {
        return Err(Error::Length);
    }
    if digest(&SHA256, chain[2]).as_ref() != root {
        return Err(Error::Certificate);
    }
    let [leaf, authority, root] = chain.map(CertificateDer::from);
    let anchor = webpki::anchor_from_trusted_cert(&root).map_err(|_| Error::Certificate)?;
    let cert = EndEntityCert::try_from(&leaf).map_err(|_| Error::Certificate)?;
    let roots = [anchor];
    let issuers = [authority];
    let path = cert
        .verify_for_usage(
            PATH_ALGORITHMS,
            &roots,
            &issuers,
            UnixTime::since_unix_epoch(Duration::from_secs(when)),
            KeyUsage::required(CODE_SIGNING),
            None,
            None,
        )
        .map_err(|_| Error::Certificate)?;
    // A wildcard TLS identity cannot act as the security collection signer.
    if path.intermediate_certificates().count() != 1
        || !cert.valid_dns_names().any(|name| name == signer)
    {
        return Err(Error::Name);
    }
    let name = DnsName::try_from(signer).map_err(|_| Error::Name)?;
    cert.verify_is_valid_for_subject_name(&ServerName::DnsName(name))
        .map_err(|_| Error::Name)?;

    // The signature is fixed-width r||s. ring verifies it directly against
    // the P-384 key authenticated by webpki above.
    let spki = cert.subject_public_key_info();
    let key = public_key(spki.as_ref()).ok_or(Error::Signature)?;
    let input = [b"Content-Signature:\0".as_slice(), body].concat();
    signature::UnparsedPublicKey::new(&signature::ECDSA_P384_SHA384_FIXED, key)
        .verify(&input, proof)
        .map_err(|_| Error::Signature)
}

fn public_key(spki: &[u8]) -> Option<&[u8]> {
    let mut fields = Der(only(spki, SEQUENCE)?);
    if fields.optional(SEQUENCE)? != alg_id::ECDSA_P384.as_ref() {
        return None;
    }
    let [0, point @ ..] = only(fields.0, BITS)? else {
        return None;
    };
    (point.len() == 97 && point[0] == 4).then_some(point)
}
