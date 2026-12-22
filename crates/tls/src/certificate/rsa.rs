use super::*;
use crate::wire::{message, vector};

const ROOT: &[u8] = include_bytes!("../../tests/rsa/root.der");
const LEAF: &[u8] = include_bytes!("../../tests/rsa/leaf.der");

#[test]
fn rsa_pkcs1_sha384_validates_a_path() {
    let identity = Identity::new("fixture.test", Trust::Explicit(ROOT)).unwrap();
    // Both nested lengths fit in 16 bits. A leading zero makes them u24.
    let mut entry = vec![0];
    entry.extend(vector(LEAF).unwrap());
    entry.extend([0, 0]);
    let body = message(0, &entry).unwrap();
    assert_eq!(identity.validate(&body).unwrap().as_ref(), LEAF);
}

#[test]
fn rsa_proof_requires_pss_and_the_exact_advertised_hash() {
    let leaf = CertificateDer::from(LEAF);
    let hash = digest::digest(&digest::SHA256, b"fixture");
    for (scheme, signature, expected) in [
        (
            0x0804u16,
            include_bytes!("../../tests/rsa/pss-sha256.sig"),
            Ok(()),
        ),
        (
            0x0805,
            include_bytes!("../../tests/rsa/pss-sha384.sig"),
            Ok(()),
        ),
        (
            0x0401,
            include_bytes!("../../tests/rsa/pkcs1-sha256.sig"),
            Err(Error::Signature),
        ),
        (
            0x0501,
            include_bytes!("../../tests/rsa/pkcs1-sha384.sig"),
            Err(Error::Signature),
        ),
    ] {
        let mut proof = scheme.to_be_bytes().to_vec();
        proof.extend(vector(signature).unwrap());
        assert_eq!(verify(&leaf, &hash, &proof), expected);
        proof[1] ^= 1;
        assert_eq!(verify(&leaf, &hash, &proof), Err(Error::Signature));
    }
}
