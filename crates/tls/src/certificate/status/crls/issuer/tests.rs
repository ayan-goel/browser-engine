use super::super::fixtures::*;
use super::*;
use std::time::{Duration, UNIX_EPOCH};

mod controls;

fn at(seconds: u64) -> Moment {
    Moment::check(UNIX_EPOCH + Duration::from_secs(seconds)).unwrap()
}

fn review(approved: [&CertificateRevocationList; 2]) -> Review<'_> {
    Review {
        approved,
        latest: None,
    }
}

fn bytes(lists: [&CertificateRevocationList; 2]) -> [&[u8]; 2] {
    lists.map(|list| list.der().as_ref())
}

#[test]
fn issue_and_age_apply_independently_to_both_lists() {
    let chain = Chain::new();
    let root = chain.root.current();
    let issuer = chain.issuer.current();
    for (index, authority) in [&chain.root, &chain.issuer].into_iter().enumerate() {
        let mut params = list(9);
        params.this_update += Duration::from_secs(1);
        let later = authority.sign(params);
        let mut pair = [&root, &issuer];
        pair[index] = &later;
        let mut policy = review(pair);
        let mut check = |time| policy.check(&chain, &bytes(pair), at(time));
        assert_eq!(check(ISSUE), Err(Refusal::Future));
        check(ISSUE + 1).unwrap();
        check(ISSUE + DAY - 1).unwrap();
        for now in [ISSUE + DAY, ISSUE + DAY + 1] {
            assert_eq!(check(now), Err(Refusal::Stale));
        }
    }
}

#[test]
fn signed_expiry_precedes_the_age_limit_and_clock_rollback_cannot_revive_it() {
    let chain = Chain::new();
    let mut params = list(9);
    params.next_update = params.this_update + Duration::from_secs(60);
    let short = chain.root.sign(params);
    let issuer = chain.issuer.current();
    let pair = [&short, &issuer];
    let mut policy = review(pair);
    let mut check = |elapsed| policy.check(&chain, &bytes(pair), at(ISSUE + elapsed));
    check(59).unwrap();
    check(59).unwrap();
    for elapsed in [60, 61] {
        assert!(matches!(
            check(elapsed),
            Err(Refusal::Certificate(webpki::Error::CrlExpired { .. }))
        ));
    }
    assert_eq!(check(59), Err(Refusal::Rollback));
    assert_eq!(check(60), Err(Refusal::Rollback));
}

#[test]
fn missing_extra_changed_and_oversized_inputs_fail_closed() {
    let chain = Chain::new();
    let root = chain.root.current();
    let issuer = chain.issuer.current();
    let mut policy = review([&root, &issuer]);
    let [a, b] = bytes([&root, &issuer]);
    let mut check = |records: &[&[u8]]| policy.check(&chain, records, at(ISSUE));
    check(&[a, b]).unwrap();
    for records in [&[][..], &[a], &[b], &[a, b, a]] {
        assert_eq!(check(records), Err(Refusal::Count));
    }
    for records in [[a, a], [b, a], [a, &b[1..]], [a, &[]]] {
        assert_eq!(check(&records), Err(Refusal::Changed));
    }
    let large = [0; MAX_BYTES + 1];
    for length in [MAX_BYTES - 1, MAX_BYTES, MAX_BYTES + 1] {
        let expected = Err(if length > MAX_BYTES {
            Refusal::Size
        } else {
            Refusal::Changed
        });
        for records in [[&large[..length], b], [a, &large[..length]]] {
            assert_eq!(check(&records), expected);
        }
    }
}

#[test]
fn either_revoked_serial_or_an_unknown_or_untrusted_issuer_stops_the_path() {
    let chain = Chain::new();
    let root = chain.root.current();
    let issuer = chain.issuer.current();
    let check =
        |pair: [&CertificateRevocationList; 2]| review(pair).check(&chain, &bytes(pair), at(ISSUE));
    use webpki::Error::{CertRevoked, InvalidCrlSignatureForPublicKey, UnknownRevocationStatus};
    assert_eq!(
        check([&chain.root.sign(list(INTERMEDIATE)), &issuer]),
        Err(Refusal::Certificate(CertRevoked))
    );
    assert_eq!(
        check([&root, &chain.issuer.sign(list(LEAF))]),
        Err(Refusal::Certificate(CertRevoked))
    );
    let other = Chain::new();
    for pair in [
        [&other.root.current(), &issuer],
        [&root, &other.issuer.current()],
    ] {
        assert_eq!(
            check(pair),
            Err(Refusal::Certificate(InvalidCrlSignatureForPublicKey))
        );
    }
    let same_name = other.root.current();
    assert_eq!(check([&root, &same_name]), Err(Refusal::Scope));
    let unknown = rcgen::CertificateParams::default()
        .self_signed(&other.root.key)
        .unwrap();
    let unknown_list = list(9).signed_by(&unknown, &other.root.key).unwrap();
    for pair in [[&unknown_list, &issuer], [&root, &unknown_list]] {
        assert_eq!(
            check(pair),
            Err(Refusal::Certificate(UnknownRevocationStatus))
        );
    }
}

#[test]
fn old_signed_status_cannot_replace_a_reviewed_revocation() {
    let chain = Chain::new();
    let root = chain.root.current();
    let mut previous = list(9);
    previous.crl_number = 1_u64.into();
    previous.this_update -= Duration::from_secs(1);
    let old = chain.issuer.sign(previous);
    let revoked = chain.issuer.sign(list(LEAF));
    let older = [&root, &old];
    let current = [&root, &revoked];
    review(older)
        .check(&chain, &bytes(older), at(ISSUE))
        .unwrap();
    let mut policy = review(current);
    assert_eq!(
        policy.check(&chain, &bytes(current), at(ISSUE)),
        Err(Refusal::Certificate(webpki::Error::CertRevoked))
    );
    assert_eq!(
        policy.check(&chain, &bytes(older), at(ISSUE)),
        Err(Refusal::Changed)
    );
}

#[test]
fn refuse_a_restricted_distribution_point_even_when_the_uri_matches() {
    let chain = Chain::new();
    let root = chain.root.current();
    let mut params = list(9);
    params.issuing_distribution_point = Some(rcgen::CrlIssuingDistributionPoint {
        distribution_point: distribution(),
        scope: Some(rcgen::CrlScope::UserCertsOnly),
    });
    let partial = chain.issuer.sign(params);
    let pair = [&root, &partial];
    assert_eq!(
        review(pair).check(&chain, &bytes(pair), at(ISSUE)),
        Err(Refusal::Scope)
    );
}

#[test]
fn a_replacement_issuer_with_the_same_name_needs_its_own_status() {
    let chain = Chain::new();
    let root = chain.root.current();
    let issuer = chain.issuer.current();
    let initial = [&root, &issuer];
    let mut policy = review(initial);
    policy.check(&chain, &bytes(initial), at(ISSUE)).unwrap();

    // Keep the anchor, DNS name and leaf serial. A new intermediate
    // key still invalidates the earlier list even in the same second.
    let replacement = Chain::under(chain.root, INTERMEDIATE + 1);
    assert_eq!(
        policy.check(&replacement, &bytes(initial), at(ISSUE)),
        Err(Refusal::Certificate(
            webpki::Error::InvalidCrlSignatureForPublicKey
        ))
    );
    let renewed = replacement.issuer.current();
    let current = [&root, &renewed];
    review(current)
        .check(&replacement, &bytes(current), at(ISSUE))
        .unwrap();
}
