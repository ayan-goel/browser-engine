//! The two issuers that ADR 241 approves, and refusal of any others.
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

const M04: &[u8] = include_bytes!("../../../../tests/issuers/e2m04.der");
const M03: &[u8] = include_bytes!("../../../../tests/chains/amazon/e2m03.cer");

/// The first digest of the approved pair, which names a file outside this crate.
fn root_digest() -> [u8; 32] {
    let hex = super::super::material::APPROVED[0];
    std::array::from_fn(|index| u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap())
}

#[test]
fn only_the_reviewed_pair_in_order_is_approved() {
    let approved = |first: [u8; 32], second: [u8; 32]| {
        let mut material = Approved::new().material();
        assert!(!material.approved());
        material.issuers[0].certificate_sha256 = first;
        material.issuers[1].certificate_sha256 = second;
        material.approved()
    };
    let root = root_digest();
    assert!(approved(root, pin(M04)));
    // The issuer approved before ADR 241 has no source any more.
    assert!(!approved(root, pin(M03)));
    assert!(!approved(pin(M04), root));
    assert!(!approved(root, root));
    assert!(!approved(pin(M04), pin(M04)));
}

#[test]
fn a_reviewed_mozilla_root_signed_the_pinned_authority() {
    let der = CertificateDer::from(M04);
    let authority = EndEntityCert::try_from(&der).unwrap();
    let roots = roots::mozilla().unwrap();
    let issued: Vec<_> = roots
        .iter()
        .filter(|root| root.subject.as_ref() == authority.issuer())
        .collect();
    let [root] = issued[..] else {
        panic!("Expected one root with this name.");
    };
    let (signed, signature) = crl::split(M04).unwrap();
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
