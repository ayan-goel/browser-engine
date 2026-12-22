//! Pin the limitations of the raw verifier separately from local refusals.
use super::*;

fn parse(list: &CertificateRevocationList) -> CertRevocationList<'_> {
    BorrowedCertRevocationList::from_der(list.der())
        .unwrap()
        .into()
}

#[test]
fn strict_webpki_alone_accepts_future_issues_and_uses_the_first_applicable_list() {
    let chain = Chain::new();
    let root = chain.root.current();
    let issuer = chain.issuer.current();
    let revoked = chain.issuer.sign(list(LEAF));
    let a = parse(&root);
    let b = parse(&issuer);
    let c = parse(&revoked);
    let now = at(ISSUE).unix();
    verify(&chain, &[&a, &b], at(ISSUE - 1).unix()).unwrap();
    verify(&chain, &[&a, &b, &c], now).unwrap();
    assert_eq!(
        verify(&chain, &[&a, &c, &b], now),
        Err(webpki::Error::CertRevoked)
    );
    for partial in [&[][..], &[&a], &[&b]] {
        assert_eq!(
            verify(&chain, partial, now),
            Err(webpki::Error::UnknownRevocationStatus)
        );
    }
    for pair in [[&issuer, &revoked], [&revoked, &issuer]] {
        assert_eq!(
            review(pair).check(&chain, &bytes(pair), at(ISSUE)),
            Err(Refusal::Scope)
        );
    }
}
