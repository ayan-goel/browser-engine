//! An otherwise sufficient set must never lend credit to an extra receipt.
use super::*;

fn evaluate(leaf: &[u8], logs: &Snapshot, inspect: impl FnOnce(&Evidence<'_>)) {
    let der = CertificateDer::from(leaf);
    let cert = EndEntityCert::try_from(&der).unwrap();
    let evidence = verified_at(&cert, &spki(AMAZON.issuer), logs, AMAZON.at).unwrap();
    inspect(&evidence);
}

fn expected() -> Vec<([u8; 32], u64)> {
    // Use the reference key file and OpenSSL times independently of the leaf parser.
    config(AMAZON.keys)
        .iter()
        .map(|key| digest(&SHA256, key).as_ref().try_into().unwrap())
        .zip([1_740_188_582_790, 1_740_188_582_857, 1_740_188_582_866])
        .collect()
}

#[test]
fn issuer_serial_and_exact_milliseconds_belong_to_one_leaf() {
    evaluate(AMAZON.leaf, &AMAZON.snapshot(), |proof| {
        assert_eq!(proof._timestamps, expected());
        assert_eq!(
            proof._issuer.as_ref(),
            digest(&SHA256, spki(AMAZON.issuer).as_ref()).as_ref()
        );
        assert_eq!(
            proof._serial,
            [
                4, 33, 63, 24, 149, 18, 140, 108, 59, 115, 245, 39, 224, 175, 36, 54
            ]
        );
        assert_eq!(format!("{proof:?}"), "Evidence { .. }");
    });
    let der = CertificateDer::from(AMAZON.leaf);
    let cert = EndEntityCert::try_from(&der).unwrap();
    assert_eq!(
        verified_at(&cert, &spki(VECTOR.issuer), &AMAZON.snapshot(), AMAZON.at).unwrap_err(),
        Failure::TooFewLogs
    );
}

#[test]
fn excluded_receipts_cannot_expand_filter_coverage() {
    for rule in 0..3 {
        let logs = AMAZON.with(|index, entry| {
            if index == 0 {
                match rule {
                    0 => entry.operator = None,
                    1 => entry.state = State::Pending,
                    _ => entry.expiry = Some((1, 2)),
                }
            }
        });
        evaluate(AMAZON.leaf, &logs, |proof| {
            assert_eq!(proof._timestamps, &expected()[1..])
        });
    }
}

#[test]
fn a_bad_or_duplicated_receipt_adds_no_coverage() {
    // The first two embedded receipts have equal wire lengths. Substituting
    // one for the other preserves the CT input outside the SCT extension.
    let mut leaf = AMAZON.leaf.to_vec();
    let first = expected()[0].0;
    let pos = leaf.windows(32).position(|bytes| bytes == first).unwrap();
    let next = expected()[1].0;
    let second = leaf.windows(32).position(|bytes| bytes == next).unwrap();
    assert_eq!(second - pos, 119);
    for offset in [pos + 39, second - 4] {
        leaf[offset] ^= 1;
        evaluate(&leaf, &AMAZON.snapshot(), |proof| {
            assert_eq!(proof._timestamps, &expected()[1..])
        });
        leaf[offset] ^= 1;
    }
    leaf.copy_within(second..second + 116, pos);
    evaluate(&leaf, &AMAZON.snapshot(), |proof| {
        assert_eq!(proof._timestamps, &expected()[1..])
    });
}
