use super::*;
use crate::certificate::status::crls::receipts::issue_with_points;
use rcgen::{CrlDistributionPoint, CrlIssuingDistributionPoint, CrlScope};

const URI: &str = "http://crl.e2m01.amazontrust.com/e2m01.crl";

fn point(uri: &str) -> CrlDistributionPoint {
    CrlDistributionPoint {
        uris: vec![uri.into()],
    }
}

fn attempt(
    points: Vec<CrlDistributionPoint>,
    scope: Option<CrlScope>,
    revoked: u64,
    role: usize,
) -> std::result::Result<(), admission::Refusal> {
    let mut a = Approved::new();
    a.leaf = issue_with_points(&a.chain, &a.logs, points);
    let mut params = revoking(revoked);
    params.issuing_distribution_point = Some(CrlIssuingDistributionPoint {
        distribution_point: point(URI),
        scope,
    });
    let signer = if role == 0 {
        &a.chain.root
    } else {
        &a.chain.issuer
    };
    let list = signer.sign(params);
    a.after(|m| m.issuers[role] = issuer(signer.cert.der(), list.der()))
}

#[test]
fn named_scope_needs_the_same_leaf_point_and_checks_revocations() {
    for scope in [None, Some(CrlScope::UserCertsOnly)] {
        assert_eq!(attempt(vec![point(URI)], scope, 9, 1), Ok(()));
        assert_eq!(
            attempt(vec![point(URI)], scope, LEAF, 1),
            Err(admission::Refusal::Certificate(webpki::Error::CertRevoked))
        );
    }
}

#[test]
fn named_scope_never_covers_a_missing_other_or_ambiguous_point() {
    for points in [
        vec![],
        vec![point("http://other.test/a")],
        vec![point(URI), point(URI)],
    ] {
        assert!(attempt(points, None, 9, 1).is_err());
    }
    assert!(attempt(vec![point(URI)], Some(CrlScope::CaCertsOnly), 9, 1).is_err());
    assert!(attempt(vec![point(URI)], None, 9, 0).is_err());
}

#[test]
fn scoped_material_requires_m01_and_the_reviewed_origin_and_path() {
    let mut material = Approved::new().material();
    material.host = "valid.rootca3.demo.amazontrust.com";
    material.path = "/";
    assert!(!super::super::scope::approved(&material));
    material.issuers[1].certificate_sha256 =
        pin(include_bytes!("../../../../tests/issuers/e2m01.der"));
    assert!(super::super::scope::approved(&material));
    material.host = "other.test";
    assert!(!super::super::scope::approved(&material));
    material.host = "valid.rootca3.demo.amazontrust.com";
    material.path = "/other";
    assert!(!super::super::scope::approved(&material));
}

#[test]
fn canonical_names_and_optional_user_scope_only() {
    use super::super::scope::issuing;
    use crate::certificate::transparency::der::{SEQUENCE, wrap};
    let uri = wrap(0x86, &[URI.as_bytes()]).unwrap();
    let names = wrap(0xa0, &[&uri]).unwrap();
    let point = wrap(0xa0, &[&names]).unwrap();
    let accepted = |body: &[&[u8]]| issuing(&wrap(SEQUENCE, body).unwrap()).is_some();
    let users = [0x81, 1, 0xff];
    assert!(accepted(&[&point]));
    assert!(accepted(&[&point, &users]));
    for tail in [
        [0x81, 1, 0],
        [0x81, 1, 1],
        [0x82, 1, 0xff],
        [0x83, 1, 0],
        [0x84, 1, 0xff],
        [0x85, 1, 0xff],
    ] {
        assert!(!accepted(&[&point, &tail]));
    }
    assert!(!accepted(&[]));
    assert!(!accepted(&[&users]));
    assert!(!accepted(&[&point, &users, &users]));
    assert!(!accepted(&[&point, &point]));
    assert!(!accepted(&[&wrap(
        0xa0,
        &[&wrap(0xa0, &[&uri, &uri]).unwrap()]
    )
    .unwrap()]));
}
