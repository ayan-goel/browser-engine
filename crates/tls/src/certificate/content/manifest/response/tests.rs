use super::*;
use crate::certificate::transparency::list::tests::build::base64;

const CHAIN: [&[u8]; 3] = [
    include_bytes!("../../../../../tests/content/signer0.der"),
    include_bytes!("../../../../../tests/content/signer1.der"),
    include_bytes!("../../../../../tests/content/signer2.der"),
];
const PROOF: &[u8; 96] = include_bytes!("../../../../../tests/content/signer.sig");

fn pem(chain: &[&[u8]]) -> String {
    chain
        .iter()
        .map(|der| {
            let body = base64(der);
            let mut block = String::from("-----BEGIN CERTIFICATE-----\r\n");
            for line in body.as_bytes().chunks(64) {
                block.push_str(std::str::from_utf8(line).unwrap());
                block.push_str("\r\n");
            }
            block + "-----END CERTIFICATE-----\r\n"
        })
        .collect()
}

fn response() -> String {
    let proof = base64(PROOF).replace('+', "-").replace('/', "_");
    format!(
        r#"{{
        "timestamp":42,
        "metadata":{{"bucket":"security-state","id":"cert-revocations",
            "signatures":[{{"mode":"p384ecdsa","signature":"{proof}","x5u":"https://example.invalid/untrusted"}}]}},
        "changes":[{{"last_modified":40,"id":"b"}},{{"last_modified":41,"id":"a"}}]
    }}"#
    )
}

#[test]
fn one_snapshot_and_no_network_authority() {
    let raw = response();
    let parsed = Response::parse(raw.as_bytes()).unwrap();
    assert_eq!(parsed.proofs, [*PROOF]);
    assert_eq!(parsed.body, br#"{"collection":"security-state/cert-revocations","data":[{"id":"a","last_modified":41},{"id":"b","last_modified":40}],"last_modified":"42"}"#);
    // A real signature for another payload under the historical test root
    // must never authenticate this collection.
    assert_eq!(
        Manifest::from_changeset(raw.as_bytes(), pem(&CHAIN).as_bytes()).err(),
        Some(Error::Certificate)
    );
}

#[test]
fn invalid_envelopes_do_not_reach_verification() {
    let raw = response();
    for (old, new) in [
        ("security-state", "security-state-preview"),
        ("cert-revocations", "onecrl"),
        ("p384ecdsa", "p256ecdsa"),
        (r#""timestamp":42"#, r#""timestamp":39"#),
        (r#""timestamp":42"#, r#""timestamp":42,"timestamp":43"#),
        (r#""changes":"#, r#""records":"#),
        (r#""signature":""#, r#""signature":"+"#),
    ] {
        let altered = raw.replace(old, new);
        assert_ne!(raw, altered);
        assert!(Response::parse(altered.as_bytes()).is_err());
    }
    for bad in [
        "A".repeat(127),
        "+".repeat(128),
        "/".repeat(128),
        "=".repeat(128),
        "A".repeat(129),
    ] {
        assert!(decode_signature(&bad).is_err());
    }
}

#[test]
fn exactly_three_bounded_pem_blocks() {
    assert_eq!(certificates(pem(&CHAIN).as_bytes()).unwrap(), CHAIN);
    let mut too_many = CHAIN.to_vec();
    too_many.push(CHAIN[2]);
    for bad in [
        pem(&too_many),
        pem(&CHAIN[..2]),
        pem(&CHAIN) + "junk",
        pem(&CHAIN).replace("END CERTIFICATE", "END OTHER"),
        pem(&[CHAIN[0], CHAIN[1], &[0; 65536]]),
    ] {
        assert!(certificates(bad.as_bytes()).is_err());
    }
}

#[test]
fn a_rotated_signer_can_authenticate_only_the_complete_snapshot() {
    use crate::certificate::status::crls::fixtures::{ISSUE, ca};
    use rcgen::{CertificateParams, ExtendedKeyUsagePurpose, KeyPair, PKCS_ECDSA_P384_SHA384};
    use ring::{
        rand::SystemRandom,
        signature::{ECDSA_P384_SHA384_FIXED_SIGNING, EcdsaKeyPair},
    };

    // Both roots and keys remain local to this test. Production always
    // requires Mozilla's pinned root even for a correctly named signer.
    let root_key = KeyPair::generate().unwrap();
    let anchor = ca("test root").self_signed(&root_key).unwrap();
    let issuer_key = KeyPair::generate().unwrap();
    let mut intermediate = ca("test signing authority");
    // webpki checks the required purpose on every non-anchor in the path.
    intermediate.extended_key_usages = vec![ExtendedKeyUsagePurpose::CodeSigning];
    let issuer = intermediate
        .signed_by(&issuer_key, &anchor, &root_key)
        .unwrap();
    let signer = KeyPair::generate_for(&PKCS_ECDSA_P384_SHA384).unwrap();
    let mut params = CertificateParams::new(vec![SECURITY_SIGNER.to_owned()]).unwrap();
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::CodeSigning];
    let leaf = params.signed_by(&signer, &issuer, &issuer_key).unwrap();
    let root = anchor.der();
    let pem = pem(&[leaf.der(), issuer.der(), root]);
    let at = ISSUE * 1000;
    let item = super::super::tests::item("a", None, at);
    let unsigned = format!(
        r#"{{"changes":[{item}],"timestamp":{at},"metadata":{{
          "bucket":"security-state","id":"cert-revocations","signatures":[
            {{"mode":"p384ecdsa","signature":"{}"}},
            {{"mode":"p384ecdsa","signature":"{}"}}
          ]}}}}"#,
        "A".repeat(128),
        "B".repeat(128)
    );
    let body = Response::parse(unsigned.as_bytes()).unwrap().body;
    let rng = SystemRandom::new();
    let key = EcdsaKeyPair::from_pkcs8(
        &ECDSA_P384_SHA384_FIXED_SIGNING,
        &signer.serialize_der(),
        &rng,
    )
    .unwrap();
    let sig = key
        .sign(&rng, &[b"Content-Signature:\0".as_slice(), &body].concat())
        .unwrap();
    let signed = unsigned.replace(
        &"B".repeat(128),
        &base64(sig.as_ref()).replace('+', "-").replace('/', "_"),
    );
    let read =
        |raw: &str| Response::parse(raw.as_bytes())?.authenticate(pem.as_bytes(), hash(root), at);
    let result = read(&signed).unwrap();
    result.match_files(&[b"a"]).unwrap();
    assert!(read(&unsigned).is_err());
    assert!(read(&signed.replace("a.filter", "b.filter")).is_err());
    assert!(Manifest::from_changeset(signed.as_bytes(), pem.as_bytes()).is_err());
}
