//! Mozilla application-services' historical non-production test vector.
//! This signer and root are usable only in the test process.
use super::*;

const BODY: &[u8] = br#"{"data":[],"last_modified":"1603992731957"}"#;
const SIGNATURE: &[u8; 96] = include_bytes!("../../../tests/content/signer.sig");
const CHAIN: [&[u8]; 3] = [
    include_bytes!("../../../tests/content/signer0.der"),
    include_bytes!("../../../tests/content/signer1.der"),
    include_bytes!("../../../tests/content/signer2.der"),
];
const HOST: &str = "remote-settings.content-signature.mozilla.org";
const AT: u64 = 1_615_559_719;

fn pin() -> [u8; 32] {
    digest(&SHA256, CHAIN[2]).as_ref().try_into().unwrap()
}

#[test]
fn historical_content_signature_requires_both_correct_chain_and_bytes() {
    verify(BODY, SIGNATURE, CHAIN, HOST, pin(), AT).unwrap();
    assert!(verify(BODY, SIGNATURE, CHAIN, HOST, PRODUCTION_ROOT, AT).is_err());
    assert!(verify(BODY, SIGNATURE, CHAIN, SECURITY_SIGNER, pin(), AT).is_err());
    assert!(verify(BODY, SIGNATURE, CHAIN, HOST, pin(), 1_900_000_000).is_err());
    let mut wrong = CHAIN;
    wrong.swap(0, 1);
    assert!(verify(BODY, SIGNATURE, wrong, HOST, pin(), AT).is_err());
    for index in [0, 1, 2] {
        let mut changed = CHAIN[index].to_vec();
        *changed.last_mut().unwrap() ^= 1;
        let mut chain = CHAIN;
        chain[index] = &changed;
        assert!(verify(BODY, SIGNATURE, chain, HOST, pin(), AT).is_err());
    }
}

#[test]
fn no_reencoded_content_or_partial_signature() {
    let changed = br#"{"data": [],"last_modified":"1603992731957"}"#;
    for body in [
        changed.as_slice(),
        &BODY[1..],
        &[],
        &[b"Content-Signature:\0".as_slice(), BODY].concat(),
    ] {
        assert!(verify(body, SIGNATURE, CHAIN, HOST, pin(), AT).is_err());
    }
    for i in [0, 47, 48, 95] {
        let mut altered = *SIGNATURE;
        altered[i] ^= 1;
        assert!(verify(BODY, &altered, CHAIN, HOST, pin(), AT).is_err());
    }
    for size in [0, 47, 48, 95] {
        assert!(verify(BODY, &SIGNATURE[..size], CHAIN, HOST, pin(), AT).is_err());
    }
}
