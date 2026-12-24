//! The same positive and negative controls as tests/ct-reference/embedded.c.
use super::*;

const LATEST_MS: u64 = 1_740_188_582_866;

#[test]
fn historical_receipts_verify_with_the_reference_controls() {
    let logs = AMAZON.snapshot();
    assert_eq!(AMAZON.count(AMAZON.leaf, &logs, AMAZON.at), Ok(3));
    assert_eq!(
        check(AMAZON.leaf, &spki(AMAZON.issuer), &logs, AMAZON.at),
        Ok(())
    );

    // Unknown logs, then a real but different issuing authority.
    assert_eq!(
        AMAZON.count(AMAZON.leaf, &VECTOR.snapshot(), AMAZON.at),
        Ok(0)
    );
    let other = include_bytes!("../../../../tests/chains/tubitak/inter.der");
    assert_eq!(
        check(AMAZON.leaf, &spki(other), &logs, AMAZON.at),
        Err(Failure::TooFewLogs)
    );

    // The checked clock has whole seconds, so receipts issued within the
    // current second count from the next one.
    let second = LATEST_MS / 1000;
    assert_eq!(AMAZON.count(AMAZON.leaf, &logs, second), Ok(0));
    assert_eq!(AMAZON.count(AMAZON.leaf, &logs, second + 1), Ok(3));
}

#[test]
fn receipts_match_the_times_the_reference_reads() {
    let precert = precert::rebuild(AMAZON.leaf).unwrap();
    let receipts = receipts::parse(precert.receipts).unwrap();
    let times: Vec<_> = receipts.iter().map(|receipt| receipt.issued_ms).collect();
    assert_eq!(times, [1_740_188_582_790, 1_740_188_582_857, LATEST_MS]);
    // The boundaries agree with the independent path fixture.
    assert_eq!(precert.lifetime.not_before, 1_740_182_400);
    assert_eq!(precert.lifetime.not_after, 1_746_057_599);
}

#[test]
fn a_leaf_without_receipts_is_absent_not_malformed() {
    let leaf = include_bytes!("../../../../tests/chains/tubitak/subj.der");
    assert_eq!(precert::rebuild(leaf).err(), Some(Failure::Absent));
}
