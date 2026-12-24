use crate::Error;
use ring::digest::{SHA256, digest};
use std::sync::LazyLock;
use webpki::{Cert, VerifiedPath};

// Common CA Database V5, CDLA-Permissive-2.0. ADR 103 records the selection
// and the independent comparison against the disclosed certificates.
const CERTIFICATES: &[u8; 3138 * 32] = include_bytes!("status/ccadb.bin");

const SNAPSHOT: [u8; 32] = [
    0x84, 0xdc, 0x19, 0x68, 0xda, 0x34, 0xf6, 0x0d, 0xe7, 0x9b, 0xd1, 0xc5, 0x82, 0x83, 0x76, 0x6f,
    0x4b, 0xcc, 0x89, 0x5c, 0xe9, 0x38, 0xbf, 0x88, 0xde, 0xa9, 0xc3, 0xbf, 0xba, 0xad, 0xa7, 0xd4,
];

const KEYS: [[u8; 32]; 5] = [
    // Izenpe.com.
    [
        0x95, 0x2c, 0x20, 0x39, 0xc0, 0x24, 0x3e, 0xb5, 0x15, 0xdd, 0x73, 0xd8, 0x3f, 0xc3, 0x64,
        0x31, 0x84, 0x87, 0x4f, 0xeb, 0x08, 0x62, 0xa9, 0x83, 0x77, 0x31, 0xed, 0x9b, 0x47, 0x42,
        0xe1, 0x7a,
    ],
    // emSign Root CA - G1.
    [
        0x37, 0x6a, 0x1a, 0x70, 0x82, 0xa5, 0x93, 0xdc, 0xcc, 0x20, 0xd5, 0x61, 0xd1, 0x19, 0xe9,
        0xab, 0x8d, 0x30, 0xf1, 0x1c, 0xc3, 0x21, 0xd0, 0xa3, 0x7f, 0xa4, 0x1f, 0x0d, 0xf2, 0x84,
        0xe0, 0x1c,
    ],
    // Firmaprofesional.
    [
        0x3b, 0x0d, 0x73, 0xb4, 0xbe, 0x4a, 0x85, 0x4a, 0xdc, 0x3e, 0x51, 0xd7, 0xef, 0x9f, 0xa4,
        0x8a, 0xef, 0xbb, 0x2c, 0xdd, 0x82, 0x4d, 0x67, 0xbd, 0xc7, 0xd7, 0xd0, 0x9a, 0x2a, 0xbc,
        0x2d, 0x43,
    ],
    // DigiCert Trusted Root G4.
    [
        0x59, 0xdf, 0x31, 0x7b, 0xfa, 0x9f, 0x4f, 0x0a, 0xb7, 0xca, 0x51, 0x4d, 0x77, 0x72, 0x29,
        0x6a, 0xa2, 0xc7, 0x65, 0xb8, 0x76, 0x64, 0xd0, 0x8b, 0x96, 0xe5, 0x73, 0x99, 0xe3, 0x64,
        0x72, 0x9c,
    ],
    // Two revoked Bayerische SSL-CA-2017-01 certificates.
    [
        0x9d, 0x36, 0xf5, 0x23, 0xc9, 0x05, 0x4b, 0x46, 0xb4, 0x75, 0xee, 0xcb, 0xd9, 0xb3, 0x2e,
        0x60, 0x0c, 0x16, 0x70, 0xb8, 0x1c, 0xab, 0x11, 0xf5, 0x5b, 0x21, 0xb2, 0x6c, 0x5e, 0x79,
        0x44, 0x2d,
    ],
];

#[derive(Clone, Copy)]
pub(super) struct Policy<'a> {
    certificates: &'a [[u8; 32]],
    keys: &'a [[u8; 32]],
}

pub(super) fn reviewed() -> crate::Result<Policy<'static>> {
    // A corrupted or partial table must stop even the first ClientHello.
    // Share the result because the bytes cannot change during the process.
    static REVIEW: LazyLock<crate::Result<Policy<'static>>> =
        LazyLock::new(|| review(CERTIFICATES));
    *REVIEW
}

fn review(bytes: &[u8]) -> crate::Result<Policy<'_>> {
    if digest(&SHA256, bytes).as_ref() != SNAPSHOT {
        return Err(Error::Certificate);
    }
    let (certificates, remainder) = bytes.as_chunks::<32>();
    if !remainder.is_empty() || !certificates.windows(2).all(|pair| pair[0] < pair[1]) {
        return Err(Error::Certificate);
    }
    Ok(Policy {
        certificates,
        keys: &KEYS,
    })
}

fn fingerprint(bytes: &[u8]) -> [u8; 32] {
    let mut pin = [0; 32];
    pin.copy_from_slice(digest(&SHA256, bytes).as_ref());
    pin
}

impl Policy<'_> {
    pub(super) fn check(&self, path: &VerifiedPath<'_>) -> Result<(), webpki::Error> {
        // INVARIANT: This callback may only veto a verified path. Unused
        // certificates supplied by the peer do not participate in trust.
        self.check_certificate(path.end_entity())?;
        for issuer in path.intermediate_certificates() {
            self.check_certificate(issuer)?;
        }
        Ok(())
    }

    fn check_certificate(&self, cert: &Cert<'_>) -> Result<(), webpki::Error> {
        let pin = fingerprint(cert.der().as_ref());
        if self.certificates.binary_search(&pin).is_ok() {
            return Err(webpki::Error::CertDistrusted);
        }
        // Compare complete DER SPKIs, including the outer sequence. This
        // also covers another issuer signing a certificate for the same key.
        if self
            .keys
            .contains(&fingerprint(cert.subject_public_key_info().as_ref()))
        {
            return Err(webpki::Error::CertDistrusted);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod alternate;

#[cfg(test)]
pub(super) mod crls;
