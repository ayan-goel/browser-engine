//! An RSA log and signed receipt extensions, absent from the Amazon leaf.
use super::*;

#[test]
fn reconstruction_matches_an_independent_encoder() {
    // python3-cryptography encoded this precertificate and OpenSSL verified
    // both receipts over it. No Rust code produced the expectation.
    let expected = include_bytes!("../../../../tests/receipts/precert.der");
    let precert = precert::rebuild(VECTOR.leaf).unwrap();
    assert_eq!(precert.tbs, expected);
    let receipts = receipts::parse(precert.receipts).unwrap();
    let extensions: Vec<_> = receipts.iter().map(|entry| entry.extensions).collect();
    assert_eq!(extensions, [&[0, 0, 5, 0, 0, 0, 0, 9][..], &[]]);
    assert_eq!(receipts[1].scheme, [4, 1]);
}

#[test]
fn both_permitted_key_types_verify() {
    let logs = VECTOR.snapshot();
    assert_eq!(VECTOR.count(VECTOR.leaf, &logs, VECTOR.at), Ok(2));
    assert_eq!(
        check(VECTOR.leaf, &spki(VECTOR.issuer), &logs, VECTOR.at),
        Ok(())
    );
    // Both logs are needed for this 90-day leaf.
    for disqualified in 0..2 {
        let logs = VECTOR.with(|index, entry| {
            if index == disqualified {
                entry.state = State::Rejected;
            }
        });
        assert_eq!(
            check(VECTOR.leaf, &spki(VECTOR.issuer), &logs, VECTOR.at),
            Err(Failure::TooFewLogs)
        );
    }
}

#[test]
fn log_state_and_expiry_shards_decide_which_receipts_count() {
    const ISSUED_MS: u64 = 1_798_675_200_123;
    const NOT_AFTER: u64 = 1_806_537_599;
    let count = |state, expiry| {
        let logs = VECTOR.with(|index, entry| {
            if index == 0 {
                entry.state = state;
                entry.expiry = expiry;
            }
        });
        VECTOR.count(VECTOR.leaf, &logs, VECTOR.at).unwrap() - 1
    };
    for state in [State::Qualified, State::Usable, State::Readonly] {
        assert_eq!(count(state, None), 1);
    }
    for state in [State::Pending, State::Rejected] {
        assert_eq!(count(state, None), 0);
    }
    for (at_ms, expected) in [(ISSUED_MS - 1, 0), (ISSUED_MS, 0), (ISSUED_MS + 1, 1)] {
        assert_eq!(count(State::Retired { at_ms }, None), expected);
    }
    for (shard, expected) in [
        ((NOT_AFTER, NOT_AFTER + 1), 1),
        ((NOT_AFTER - 1, NOT_AFTER), 0),
        ((NOT_AFTER + 1, NOT_AFTER + 2), 0),
    ] {
        assert_eq!(count(State::Usable, Some(shard)), expected);
    }
}
