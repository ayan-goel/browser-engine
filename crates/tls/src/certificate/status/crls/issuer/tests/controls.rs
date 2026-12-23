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
            Review::new(&chain, pair).check(&chain, &bytes(pair), at(ISSUE)),
            Err(Refusal::Scope)
        );
    }
}

#[test]
fn signed_lists_do_not_transfer_a_review_to_reissued_certificates() {
    let mut chain = Chain::new();
    let root = chain.root.current();
    let issuer = chain.issuer.current();
    let pair = [&root, &issuer];
    let records = bytes(pair);
    let now = at(ISSUE);
    let lists = [&parse(&root), &parse(&issuer)];

    // Each replacement is independently valid with the original lists.
    // Only the exact path review distinguishes it from the previous path.
    let mut policy = Review::new(&chain, pair);
    policy.check(&chain, &records, now).unwrap();
    let mut params = chain.leaf.params().clone();
    params.serial_number = Some((LEAF + 1).into());
    let replacement = params
        .signed_by(
            &rcgen::KeyPair::generate().unwrap(),
            &chain.issuer.cert,
            &chain.issuer.key,
        )
        .unwrap();
    let original = std::mem::replace(&mut chain.leaf, replacement);
    verify(&chain, &lists, now.unix()).unwrap();
    assert_eq!(policy.check(&chain, &records, now), Err(Refusal::Changed));

    // Restoring the original bytes must not erase the later observation
    // made while refusing a changed path.
    let later = at(ISSUE + 1);
    assert_eq!(policy.check(&chain, &records, later), Err(Refusal::Changed));
    chain.leaf = original;
    assert_eq!(policy.check(&chain, &records, now), Err(Refusal::Rollback));
    policy.check(&chain, &records, later).unwrap();

    let mut policy = Review::new(&chain, pair);
    policy.check(&chain, &records, now).unwrap();
    let mut params = chain.issuer.cert.params().clone();
    params.serial_number = Some((INTERMEDIATE + 1).into());
    chain.issuer.cert = params
        .signed_by(&chain.issuer.key, &chain.root.cert, &chain.root.key)
        .unwrap();
    verify(&chain, &lists, now.unix()).unwrap();
    assert_eq!(policy.check(&chain, &records, now), Err(Refusal::Changed));

    let mut policy = Review::new(&chain, pair);
    policy.check(&chain, &records, now).unwrap();
    let mut params = chain.root.cert.params().clone();
    params.serial_number = Some(11_u64.into());
    chain.root.cert = params.self_signed(&chain.root.key).unwrap();
    verify(&chain, &lists, now.unix()).unwrap();
    assert_eq!(policy.check(&chain, &records, now), Err(Refusal::Changed));
}
