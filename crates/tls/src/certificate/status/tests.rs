use super::*;
use crate::certificate::{Identity, Moment, Trust, admission::Refusal};
use crate::wire::{message, vector};
use rustls_pki_types::{CertificateDer, pem::PemObject};
use std::time::{Duration, UNIX_EPOCH};
use webpki::EndEntityCert;

#[test]
fn a_listed_leaf_fails_the_real_certificate_message() {
    const LEAF: &[u8] = include_bytes!("../../../tests/rsa/leaf.der");
    let root = include_bytes!("../../../tests/rsa/root.der");
    let mut identity = Identity::new("fixture.test", Trust::Explicit(root)).unwrap();
    let mut entry = vec![0];
    entry.extend(vector(LEAF).unwrap());
    entry.extend([0, 0]);
    let body = message(0, &entry).unwrap();
    identity.validate(&body).unwrap();

    // Deny the known-good test leaf on this identity only. No caller
    // can override the compiled policy.
    static DENIED: LazyLock<[[u8; 32]; 1]> = LazyLock::new(|| [fingerprint(LEAF)]);
    identity.status.certificates = DENIED.as_slice();
    assert_eq!(identity.validate(&body), Err(Error::Certificate));

    // A generic public failure could hide a skipped exclusion. Compare
    // the internal reasons on the same RSA path at a fixed reviewed time.
    let at = Moment::check(UNIX_EPOCH + Duration::from_secs(1_798_000_000)).unwrap();
    let mut public = Identity::new("fixture.test", Trust::Public(at)).unwrap();
    public.use_fixture_root(root);
    let der = CertificateDer::from(LEAF);
    let leaf = EndEntityCert::try_from(&der).unwrap();
    assert_eq!(
        public.admit(&leaf, &[]),
        Err(Refusal::Certificate(webpki::Error::UnknownRevocationStatus))
    );
    public.status.certificates = DENIED.as_slice();
    assert_eq!(
        public.admit(&leaf, &[]),
        Err(Refusal::Certificate(webpki::Error::CertDistrusted))
    );
}

#[test]
fn corrupted_and_partial_snapshots_are_terminal() {
    let mut bytes = CERTIFICATES.to_vec();
    bytes[10] ^= 1;
    for candidate in [&bytes[..], &CERTIFICATES[32..], &[]] {
        assert_eq!(review(candidate).err(), Some(Error::Certificate));
    }
}

#[test]
fn dated_keys_and_bayerische_siblings_match_independently_of_der_denials() {
    let policy = reviewed().unwrap();
    let keys_only = Policy {
        certificates: &[],
        ..policy
    };
    let certs_only = Policy {
        keys: &[],
        ..policy
    };
    let dated = CertificateDer::pem_slice_iter(include_bytes!("../../../tests/dated-roots.pem"))
        .map(Result::unwrap)
        .chain([CertificateDer::from_slice(include_bytes!(
            "../../../tests/status/digicert-g4.der"
        ))]);
    let mut matched = Vec::new();
    for der in dated {
        let cert = EndEntityCert::try_from(&der).unwrap();
        assert_eq!(
            keys_only.check_certificate(&cert),
            Err(webpki::Error::CertDistrusted)
        );
        matched.push(fingerprint(cert.subject_public_key_info().as_ref()));
    }
    for der in [
        CertificateDer::from_slice(include_bytes!("../../../tests/status/bayerische-may.der")),
        CertificateDer::from_slice(include_bytes!("../../../tests/status/bayerische-june.der")),
    ] {
        let cert = EndEntityCert::try_from(&der).unwrap();
        for source in [certs_only, keys_only] {
            assert_eq!(
                source.check_certificate(&cert),
                Err(webpki::Error::CertDistrusted)
            );
        }
        matched.push(fingerprint(cert.subject_public_key_info().as_ref()));
    }
    matched.sort();
    matched.dedup();
    let mut expected = KEYS;
    expected.sort();
    assert_eq!(matched, expected);
}

#[test]
fn every_missing_der_fingerprint_is_blocked() {
    // The reports give fingerprints even when the certificates are absent.
    // Compare those directly, without inventing substitute certificates.
    let policy = reviewed().unwrap();
    let missing = include_str!("../../../tests/status/missing.sha256");
    assert_eq!(missing.lines().count(), 15);
    for line in missing.lines() {
        assert_eq!(line.len(), 64);
        let mut pin = [0; 32];
        for (byte, pair) in pin.iter_mut().zip(line.as_bytes().chunks_exact(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        assert!(policy.certificates.binary_search(&pin).is_ok());
    }
}

#[test]
fn december_update_adds_three_intermediates_and_preserves_every_old_denial() {
    let policy = reviewed().unwrap();
    let additions: Vec<[u8; 32]> = include_str!("../../../tests/status/december-28.sha256")
        .lines()
        .map(|line| {
            assert_eq!(line.len(), 64);
            std::array::from_fn(|i| u8::from_str_radix(&line[i * 2..i * 2 + 2], 16).unwrap())
        })
        .collect();
    assert_eq!(additions.len(), 3);
    assert!(additions.windows(2).all(|pair| pair[0] < pair[1]));
    for pin in &additions {
        assert!(policy.certificates.binary_search(pin).is_ok());
    }

    // Removing only these three from the sorted table must recover
    // the entire ADR 103 snapshot, including denials on duplicate rows.
    let mut previous = Vec::new();
    for pin in policy.certificates {
        if !additions.contains(pin) {
            previous.extend_from_slice(pin);
        }
    }
    assert_eq!(previous.len(), 3138 * 32);
    assert_eq!(
        fingerprint(&previous),
        [
            0x84, 0xdc, 0x19, 0x68, 0xda, 0x34, 0xf6, 0x0d, 0xe7, 0x9b, 0xd1, 0xc5, 0x82, 0x83,
            0x76, 0x6f, 0x4b, 0xcc, 0x89, 0x5c, 0xe9, 0x38, 0xbf, 0x88, 0xde, 0xa9, 0xc3, 0xbf,
            0xba, 0xad, 0xa7, 0xd4,
        ]
    );
}
