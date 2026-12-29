use super::*;
use crate::certificate::signed::{crl, scope};
use crate::certificate::status::crls::fixtures::list;
use rcgen::{CrlDistributionPoint, CrlIssuingDistributionPoint, CrlScope};

const ROLES: [(&[u8], &str); 4] = [
    (
        include_bytes!("../../../../tests/issuers/e2m01.der"),
        "e2m01",
    ),
    (
        include_bytes!("../../../../tests/issuers/e2m02.der"),
        "e2m02",
    ),
    (
        include_bytes!("../../../../tests/chains/amazon/e2m03.cer"),
        "e2m03",
    ),
    (
        include_bytes!("../../../../tests/issuers/e2m04.der"),
        "e2m04",
    ),
];

fn point(role: &str) -> CrlDistributionPoint {
    CrlDistributionPoint {
        uris: vec![format!("http://crl.{role}.amazontrust.com/{role}.crl")],
    }
}

#[test]
fn list_name_must_match_the_exact_pinned_signer() {
    let site = Site::new();
    let signer = &site.chain.issuer;
    let cert = EndEntityCert::try_from(signer.cert.der()).unwrap();
    for (_, role) in ROLES {
        let mut params = list(9);
        params.issuing_distribution_point = Some(CrlIssuingDistributionPoint {
            distribution_point: point(role),
            scope: Some(CrlScope::UserCertsOnly),
        });
        let signed = signer.sign(params);
        let status = crl::browser(signed.der(), &cert).unwrap();
        let encoded = status.list.issuing_distribution_point().unwrap();
        for (der, subject) in ROLES {
            assert_eq!(
                scope::matches_issuer(fingerprint(der), encoded),
                role == subject
            );
        }
        assert!(!scope::matches_issuer(
            fingerprint(signer.cert.der()),
            encoded
        ));
        assert_eq!(crl::read(signed.der(), &cert).is_ok(), role == "e2m01");
        // Signing a list for the right URL with a synthetic key never
        // gives that key the real issuer's identity in the browser.
        let mut records = site.records();
        records[1].list = signed.der();
        records[1].list_sha256 = fingerprint(signed.der());
        assert!(site.read(&records).is_err());
    }
}

#[test]
fn the_leaf_cannot_claim_another_sister_issuers_point() {
    let site = Site::new();
    for (_, name) in ROLES {
        let issued = issue_for(&site.chain, &site.logs, vec![point(name)], "a.test");
        for (_, other) in ROLES {
            let expected = point(other);
            assert_eq!(
                scope::covers(issued.cert.der(), expected.uris[0].as_bytes()).is_some(),
                name == other
            );
        }
        let mixed = issue_for(
            &site.chain,
            &site.logs,
            vec![point(name), point(name)],
            "a.test",
        );
        assert!(scope::covers(mixed.cert.der(), point(name).uris[0].as_bytes()).is_none());
    }
}
