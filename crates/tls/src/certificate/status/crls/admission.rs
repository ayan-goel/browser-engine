use super::fixtures::*;
use crate::certificate::{Identity, Moment, Trust, admission::Refusal};
use std::time::{Duration, UNIX_EPOCH};
use webpki::{BorrowedCertRevocationList, CertRevocationList, EndEntityCert, Error};

fn parse(list: &rcgen::CertificateRevocationList) -> CertRevocationList<'_> {
    BorrowedCertRevocationList::from_der(list.der())
        .unwrap()
        .into()
}

#[test]
fn public_status_requires_both_issuer_coverage_and_transparency() {
    let chain = Chain::new();
    let at = Moment::check(UNIX_EPOCH + Duration::from_secs(ISSUE)).unwrap();
    let mut identity = Identity::new("fixture.test", Trust::Public(at)).unwrap();
    identity.use_fixture_root(chain.root.cert.der());
    let leaf = EndEntityCert::try_from(chain.leaf.der()).unwrap();
    let issuers = std::slice::from_ref(chain.issuer.cert.der());
    // Exercise strict signature, depth and expiry checks independently
    // of the test review. These lists never enter a client handshake.
    let check = |lists: &[&CertRevocationList<'_>], at| {
        identity
            .public_admission(&leaf, issuers, at, lists, None)
            .unwrap_err()
    };
    let root = chain.root.current();
    let issuer = chain.issuer.current();
    let a = parse(&root);
    let b = parse(&issuer);
    for partial in [&[][..], &[&a], &[&b]] {
        assert_eq!(
            check(partial, at),
            Refusal::Certificate(Error::UnknownRevocationStatus)
        );
    }
    let revoked = chain.issuer.sign(list(LEAF));
    assert_eq!(
        check(&[&a, &parse(&revoked)], at),
        Refusal::Certificate(Error::CertRevoked)
    );
    let wrong = Chain::new().root.current();
    assert_eq!(
        check(&[&parse(&wrong), &b], at),
        Refusal::Certificate(Error::InvalidCrlSignatureForPublicKey)
    );
    let expiry = Moment::check(UNIX_EPOCH + Duration::from_secs(ISSUE + 2 * DAY)).unwrap();
    assert!(matches!(
        check(&[&a, &b], expiry),
        Refusal::Certificate(Error::CrlExpired { .. })
    ));
    assert_eq!(check(&[&a, &b], at), Refusal::MissingTransparency);
}
