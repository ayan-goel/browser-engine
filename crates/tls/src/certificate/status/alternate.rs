use super::*;
use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, KeyPair};
use rustls_pki_types::{CertificateDer, UnixTime};
use std::time::Duration;
use webpki::{EndEntityCert, KeyUsage, ring};

fn authority(name: &str) -> CertificateParams {
    let mut params = CertificateParams::default();
    params.distinguished_name.push(DnType::CommonName, name);
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params
}

#[test]
fn every_candidate_issuer_is_checked_but_unused_certificates_do_not_veto() {
    let key = KeyPair::generate().unwrap();
    let root = authority("root").self_signed(&key).unwrap();
    let anchor = webpki::anchor_from_trusted_cert(root.der()).unwrap();
    let shared = KeyPair::generate().unwrap();
    // Same signing key and name, distinct serials. Both candidates must
    // really validate before their exclusions can tell the cases apart.
    let issue = |serial: u64| {
        let mut params = authority("issuer");
        params.serial_number = Some(serial.into());
        params.signed_by(&shared, &root, &key).unwrap()
    };
    let first = issue(1);
    let second = issue(2);
    let leaf = CertificateParams::new(vec!["fixture.test".into()])
        .unwrap()
        .signed_by(&KeyPair::generate().unwrap(), &first, &shared)
        .unwrap();
    let leaf = EndEntityCert::try_from(leaf.der()).unwrap();
    let verify = |policy: Policy<'_>, candidates: &[CertificateDer<'_>]| {
        leaf.verify_for_usage(
            &[ring::ECDSA_P256_SHA256],
            std::slice::from_ref(&anchor),
            candidates,
            UnixTime::since_unix_epoch(Duration::from_secs(1_798_000_000)),
            KeyUsage::server_auth(),
            None,
            Some(&|path| policy.check(path)),
        )
        .map(|_| ())
    };
    let first_only = std::slice::from_ref(first.der());
    let both = [first.der().clone(), second.der().clone()];
    let policy = reviewed().unwrap();
    verify(policy, first_only).unwrap();
    let certificates = [fingerprint(first.der())];
    let exact = Policy {
        certificates: &certificates,
        ..policy
    };
    assert_eq!(
        verify(exact, first_only),
        Err(webpki::Error::CertDistrusted)
    );
    verify(exact, &both).unwrap();
    let keys = [fingerprint(&shared.public_key_der())];
    let excluded = Policy {
        keys: &keys,
        ..policy
    };
    assert_eq!(verify(excluded, &both), Err(webpki::Error::CertDistrusted));
}
