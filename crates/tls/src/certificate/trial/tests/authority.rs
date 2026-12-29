//! The issuers that ADR 258 approves, and refusal of any others.
use super::super::{
    super::{
        roots,
        transparency::{
            Key,
            der::{SEQUENCE, wrap},
        },
    },
    crl,
};
use super::*;

const M01: &[u8] = include_bytes!("../../../../tests/issuers/e2m01.der");
const M02: &[u8] = include_bytes!("../../../../tests/issuers/e2m02.der");
const M04: &[u8] = include_bytes!("../../../../tests/issuers/e2m04.der");
const M03: &[u8] = include_bytes!("../../../../tests/chains/amazon/e2m03.cer");

/// The digest of the approved root, which names a file outside this crate.
fn root_digest() -> [u8; 32] {
    let hex = super::super::material::ROOT;
    std::array::from_fn(|index| u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap())
}

#[test]
fn only_the_root_and_one_sister_issuer_are_approved() {
    let approved = |first: [u8; 32], second: [u8; 32]| {
        let mut material = Approved::new().material();
        assert!(!material.approved());
        material.issuers[0].certificate_sha256 = first;
        material.issuers[1].certificate_sha256 = second;
        material.approved()
    };
    let root = root_digest();
    for authority in [M01, M03, M04] {
        assert!(approved(root, pin(authority)));
        assert!(!approved(pin(authority), pin(authority)));
    }
    // Any other certificate stays refused, even one the same root signed.
    assert!(!approved(root, pin(b"Amazon ECDSA 256 M02")));
    assert!(!approved(root, pin(M02)));
    assert!(!approved(pin(M04), root));
    assert!(!approved(root, root));
}

#[test]
fn a_reviewed_mozilla_root_signed_each_pinned_authority() {
    for authority in [M01, M02, M03, M04] {
        signed_by_one_root(authority);
    }
}

fn signed_by_one_root(bytes: &'static [u8]) {
    let der = CertificateDer::from(bytes);
    let authority = EndEntityCert::try_from(&der).unwrap();
    let roots = roots::mozilla().unwrap();
    let issued: Vec<_> = roots
        .iter()
        .filter(|root| root.subject.as_ref() == authority.issuer())
        .collect();
    let [root] = issued[..] else {
        panic!("Expected one root with this name.");
    };
    let (signed, signature) = crl::split(bytes).unwrap();
    let verifies = |key: &[u8]| {
        let spki = wrap(SEQUENCE, &[key]).unwrap();
        Key::read(&spki).is_some_and(|key| key.verify([4, 3], signed, signature))
    };
    assert!(verifies(&root.subject_public_key_info));
    let others = roots.iter().filter(|other| *other != root);
    assert!(
        !others
            .into_iter()
            .any(|other| verifies(&other.subject_public_key_info))
    );
}
