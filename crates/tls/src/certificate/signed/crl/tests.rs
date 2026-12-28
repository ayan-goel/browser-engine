//! Public outputs from an ephemeral local issuer. No signing key is retained.
use super::*;
use crate::certificate::status::crls::fixtures::{ca, list};
use rustls_pki_types::CertificateDer;

const ISSUER: &[u8] = include_bytes!("../../../../tests/rsa/issuer.der");
const RSA: [&[u8]; 4] = [
    include_bytes!("../../../../tests/rsa/pkcs1-sha256.crl"),
    include_bytes!("../../../../tests/rsa/pkcs1-sha384.crl"),
    include_bytes!("../../../../tests/rsa/pss-sha256.crl"),
    include_bytes!("../../../../tests/rsa/pss-sha384.crl"),
];

#[test]
fn exact_rsa_algorithms_only_and_every_signature_matters() {
    let der = CertificateDer::from(ISSUER);
    let issuer = EndEntityCert::try_from(&der).unwrap();
    for list in RSA {
        let status = browser(list, &issuer).unwrap();
        assert_eq!(status.expires - status.issued, 2 * 86_400);
        assert!(read(list, &issuer).is_err());
        let mut changed = list.to_vec();
        *changed.last_mut().unwrap() ^= 1;
        assert_eq!(browser(&changed, &issuer).err(), Some(Refusal::Signature));
    }
    // A valid signature with a different PSS salt length is outside the
    // reviewed profile. Comparing just the algorithm OID would miss this.
    let other = include_bytes!("../../../../tests/rsa/long-pss-sha256.crl");
    assert_eq!(browser(other, &issuer).err(), Some(Refusal::Status));
}

#[test]
fn p384_list_requires_the_issuing_key() {
    let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P384_SHA384).unwrap();
    let cert = ca("intermediate").self_signed(&key).unwrap();
    let issued = list(9).signed_by(&cert, &key).unwrap();
    let issuer = EndEntityCert::try_from(cert.der()).unwrap();
    browser(issued.der(), &issuer).unwrap();
    assert!(read(issued.der(), &issuer).is_err());
    let wrong_key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P384_SHA384).unwrap();
    let wrong = ca("intermediate").self_signed(&wrong_key).unwrap();
    let wrong = EndEntityCert::try_from(wrong.der()).unwrap();
    assert_eq!(
        browser(issued.der(), &wrong).err(),
        Some(Refusal::Signature)
    );
}

#[test]
fn the_signed_algorithm_must_match_the_outer_one() {
    let first = Proof::parse(RSA[0]).unwrap();
    let other = Proof::parse(RSA[1]).unwrap();
    assert!(Signed::read(first.signed, first.algorithm).is_some());
    assert!(Signed::read(first.signed, other.algorithm).is_none());
}
