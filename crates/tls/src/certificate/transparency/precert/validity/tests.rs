use super::*;
use crate::certificate::transparency::der::{SEQUENCE, only, wrap};

fn read(start: (u8, &str), end: (u8, &str)) -> Option<Lifetime> {
    let encode = |(tag, text): (u8, &str)| wrap(tag, &[text.as_bytes()]).unwrap();
    let body = wrap(SEQUENCE, &[&encode(start), &encode(end)]).unwrap();
    Lifetime::read(only(&body, SEQUENCE).unwrap())
}

#[test]
fn calendar_values_match_known_seconds() {
    // Values from GNU date, including the epoch, a leap day, the century
    // rule and the change from two-digit to four-digit years.
    for (tag, text, expected) in [
        (UTC, "700101000000Z", 0),
        (UTC, "000229235959Z", 951_868_799),
        (UTC, "250222000000Z", 1_740_182_400),
        (UTC, "491231235959Z", 2_524_607_999),
        (GENERALIZED, "20500101000000Z", 2_524_608_000),
        (GENERALIZED, "21000301000000Z", 4_107_542_400),
    ] {
        let found = read((tag, text), (tag, text)).unwrap();
        assert_eq!((found.not_before, found.not_after), (expected, expected));
        assert_eq!(found.days(), Some(1));
    }
}

#[test]
fn impossible_or_loose_dates_are_refused() {
    let good = (UTC, "270101000000Z");
    for bad in [
        (UTC, "691231235959Z"),
        (UTC, "270229000000Z"),
        (UTC, "270001000000Z"),
        (UTC, "271301000000Z"),
        (UTC, "270100000000Z"),
        (UTC, "270101240000Z"),
        (UTC, "270101006000Z"),
        (UTC, "270101000060Z"),
        (UTC, "2701010000Z"),
        (UTC, "270101000000"),
        (UTC, "270101000000+0000"),
        (UTC, "27010100000 Z"),
        (UTC, ""),
        (GENERALIZED, "21000229000000Z"),
        (GENERALIZED, "20270101000000.5Z"),
        (INTEGER, "270101000000Z"),
    ] {
        assert_eq!(read(good, bad), None, "{bad:?}");
        assert_eq!(read(bad, good), None, "{bad:?}");
    }
}

const INTEGER: u8 = 0x02;

#[test]
fn reversed_intervals_have_no_tier() {
    let day = |text| (UTC, text);
    let found = read(day("270102000000Z"), day("270101000000Z")).unwrap();
    assert_eq!(found.days(), None);
}
