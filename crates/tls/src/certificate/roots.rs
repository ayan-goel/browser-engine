use crate::{Error, Result};
use ring::digest::{self, SHA256};
use rustls_pki_types::TrustAnchor;
use std::sync::LazyLock;

// ADR 056 pins the full reviewed input independently of the excluded keys.
const SNAPSHOT: [u8; 32] = [
    0xbf, 0xbb, 0x0d, 0x74, 0xdf, 0x2c, 0xdd, 0x02, 0xc1, 0x44, 0x2e, 0xc5, 0xba, 0x43, 0x6f, 0xf0,
    0xbb, 0x51, 0xd4, 0x6a, 0xa6, 0xc8, 0xb8, 0x5b, 0x29, 0x3b, 0xe4, 0xf7, 0xbb, 0xef, 0x70, 0x23,
];

// Hash webpki's subject_public_key_info contents, which omit the outer DER
// sequence. A change of subject or position must never evade an exclusion.
const DATED_KEYS: [[u8; 32]; 3] = [
    // Izenpe.com
    [
        0x1e, 0x22, 0xa0, 0x5d, 0x7a, 0x34, 0x6a, 0xcc, 0x13, 0x43, 0x9d, 0x2b, 0x80, 0x63, 0x01,
        0x58, 0x92, 0x61, 0xce, 0xcc, 0x21, 0xa1, 0xd8, 0x0d, 0xf0, 0x33, 0xef, 0x3d, 0x37, 0x58,
        0x81, 0x33,
    ],
    // emSign Root CA - G1
    [
        0xca, 0xb0, 0xf2, 0xc8, 0xbb, 0xee, 0x0c, 0x48, 0x08, 0xd7, 0x84, 0x2c, 0xa2, 0xa8, 0x4b,
        0x9c, 0x4c, 0x61, 0xd5, 0x64, 0xf3, 0xb3, 0xdb, 0x2d, 0x34, 0xc9, 0xb8, 0x2b, 0x7d, 0x38,
        0x53, 0x0d,
    ],
    // Firmaprofesional CIF A62634068
    [
        0x4e, 0x6e, 0x6d, 0x51, 0x9e, 0x9d, 0x6a, 0xe9, 0xd9, 0x00, 0x19, 0x85, 0x5f, 0x4c, 0xb8,
        0x7a, 0xaa, 0x55, 0xd8, 0x3d, 0x75, 0x76, 0x52, 0xa0, 0x45, 0x1b, 0x79, 0x72, 0x29, 0xab,
        0xc9, 0xb0,
    ],
];

pub(super) fn mozilla() -> Result<&'static [TrustAnchor<'static>]> {
    // The compiled input is immutable. Share the reviewed slice across flights
    // and keep a failed review terminal for the lifetime of this build.
    static ROOTS: LazyLock<Result<Vec<TrustAnchor<'static>>>> =
        LazyLock::new(|| reviewed(webpki_roots::TLS_SERVER_ROOTS));
    ROOTS.as_deref().map_err(|error| *error)
}

fn reviewed(roots: &[TrustAnchor<'static>]) -> Result<Vec<TrustAnchor<'static>>> {
    // INVARIANT: No partial or unreviewed set can reach webpki. Reject even
    // equal-size substitutions and changes to excluded anchors before filtering.
    if roots.len() != 112 || fingerprint(roots).as_ref() != SNAPSHOT {
        return Err(Error::Certificate);
    }
    let retained: Vec<_> = roots
        .iter()
        .filter(|root| !excluded(root))
        .cloned()
        .collect();
    if retained.len() != 109 {
        return Err(Error::Certificate);
    }
    Ok(retained)
}

fn excluded(root: &TrustAnchor<'_>) -> bool {
    let key = digest::digest(&SHA256, root.subject_public_key_info.as_ref());
    DATED_KEYS.iter().any(|pin| pin == key.as_ref())
}

fn fingerprint(roots: &[TrustAnchor<'_>]) -> digest::Digest {
    // The reviewed keys are unique. Sort only the references used for the
    // digest so webpki receives the original anchor order and constraints.
    let mut ordered: Vec<_> = roots.iter().collect();
    ordered.sort_unstable_by_key(|root| root.subject_public_key_info.as_ref());
    let mut hash = digest::Context::new(&SHA256);
    for root in ordered {
        field(&mut hash, &root.subject);
        field(&mut hash, &root.subject_public_key_info);
        hash.update(&[u8::from(root.name_constraints.is_some())]);
        if let Some(constraints) = &root.name_constraints {
            field(&mut hash, constraints);
        }
    }
    hash.finish()
}

fn field(hash: &mut digest::Context, bytes: &[u8]) {
    // Prefix lengths keep adjacent fields unambiguous across architectures.
    hash.update(&(bytes.len() as u64).to_be_bytes());
    hash.update(bytes);
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod paths;
