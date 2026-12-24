//! Refusals while transcribing a log set, before any receipt is read.
use super::*;

fn build(entries: &[Entry<'_>]) -> Option<Snapshot> {
    Snapshot::new(entries, 0, Verified::Fixture)
}

#[test]
fn one_bad_entry_refuses_the_whole_set() {
    let keys = config(VECTOR.keys);
    let good = [usable(&keys[0]), usable(&keys[1])];
    assert!(build(&good).is_some());
    assert!(build(&[]).is_none());
    // The same key twice, even when only one record disqualifies the log.
    let mut conflict = usable(&keys[0]);
    conflict.state = State::Rejected;
    assert!(build(&[good[0], good[1], conflict]).is_none());
    for (start, end) in [(5, 5), (6, 5)] {
        let mut reversed = good[1];
        reversed.expiry = Some((start, end));
        assert!(build(&[good[0], reversed]).is_none());
    }
    // Neither a truncated key nor one with trailing or excess bytes.
    for key in &keys {
        for bad in [
            &key[..key.len() - 1],
            &[&key[..], &[0]].concat(),
            &[0; 1101],
            &[],
        ] {
            assert!(build(&[usable(bad)]).is_none());
        }
    }
    // A compressed point, unused bits and an unsupported curve identifier.
    for (offset, bit) in [(26, 6), (25, 1), (22, 1)] {
        let mut key = keys[0].clone();
        key[offset] ^= bit;
        assert!(build(&[usable(&key)]).is_none());
    }
}

#[test]
fn the_number_of_logs_is_bounded() {
    let key = &config(VECTOR.keys)[0];
    // Distinct bytes give distinct IDs. Points are checked only on use.
    let keys: Vec<_> = (0..=MAX_LOGS as u16)
        .map(|index| [&key[..89], &index.to_be_bytes()].concat())
        .collect();
    let entries: Vec<_> = keys.iter().map(|key| usable(key)).collect();
    assert!(build(&entries[..MAX_LOGS]).is_some());
    assert!(build(&entries).is_none());
}

#[test]
fn a_set_expires_at_exactly_seven_days_and_never_predates_its_fetch() {
    let logs = AMAZON.snapshot();
    let week = 7 * 86_400;
    let issuer = spki(AMAZON.issuer);
    for (now, expected) in [
        (AMAZON.at - 1, Err(Failure::Stale)),
        (AMAZON.at, Ok(())),
        (AMAZON.at + week - 1, Ok(())),
        (AMAZON.at + week, Err(Failure::Stale)),
    ] {
        assert_eq!(check(AMAZON.leaf, &issuer, &logs, now), expected);
    }
}
