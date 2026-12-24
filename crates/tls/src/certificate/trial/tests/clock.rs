//! Ages, expiry and a clock that moves the wrong way.
use super::*;

const WEEK: u64 = 7 * DAY;

/// Judges at `now` with a list fetched at `fetched`.
fn at(approved: &Approved, fetched: u64, now: u64) -> std::result::Result<(), admission::Refusal> {
    NOW.set(now);
    approved.after(|material| material.logs.fetched = fetched)
}

#[test]
fn the_log_list_expires_seven_days_after_our_fetch() {
    let approved = Approved::new();
    assert_eq!(at(&approved, ISSUE - WEEK + 1, ISSUE), Ok(()));
    assert_eq!(at(&approved, ISSUE - WEEK, ISSUE), evidence(Refusal::Stale));
    assert_eq!(at(&approved, ISSUE + 1, ISSUE), evidence(Refusal::Stale));
}

#[test]
fn a_revocation_list_lasts_less_than_one_day_from_its_issue() {
    let approved = Approved::new();
    let fetched = ISSUE - DAY;
    // The lists themselves promise two days.
    assert_eq!(at(&approved, fetched, ISSUE + DAY - 1), Ok(()));
    for now in [ISSUE - 1, ISSUE + DAY] {
        assert_eq!(at(&approved, fetched, now), evidence(Refusal::Issued));
    }
}

#[test]
fn each_list_expires_at_its_own_earlier_deadline() {
    let approved = Approved::new();
    for index in 0..2 {
        let authority = [&approved.chain.root, &approved.chain.issuer][index];
        let mut params = revoking(9);
        params.next_update = params.this_update + Duration::from_secs(3600);
        let list = authority.sign(params);
        for (now, expected) in [
            (ISSUE + 3599, Ok(())),
            (ISSUE + 3600, evidence(Refusal::Issued)),
        ] {
            NOW.set(now);
            let result = approved.after(|material| {
                material.issuers[index] = issuer(authority.cert.der(), list.der());
            });
            assert_eq!(result, expected);
        }
    }
}

#[test]
fn a_clock_that_moves_back_is_refused_by_every_clone() {
    let approved = Approved::new();
    let trial = approved.trial();
    NOW.set(ISSUE + 60);
    assert_eq!(trial.check(), Ok(()));
    NOW.set(ISSUE + 59);
    assert_eq!(trial.clone().check(), Err(Error::Clock));
    assert_eq!(approved.admit(&trial), evidence(Refusal::Regressed));
    NOW.set(ISSUE + 60);
    assert_eq!(approved.admit(&trial), Ok(()));
}

#[test]
fn evidence_seen_to_expire_cannot_be_revived() {
    let approved = Approved::new();
    let trial = approved.trial();
    // The second reading also lies outside the reviewed root window.
    for later in [ISSUE + DAY, ISSUE + 365 * DAY] {
        NOW.set(later);
        assert!(trial.check().is_err());
        NOW.set(ISSUE);
        assert_eq!(trial.check(), Err(Error::Clock));
    }
}

#[test]
fn an_implausible_clock_is_refused() {
    let trial = Approved::new().trial();
    NOW.set(0);
    assert_eq!(trial.check(), Err(Error::Clock));
    let before = || UNIX_EPOCH - Duration::from_secs(1);
    let trial = Trial::with(Approved::new().material(), before);
    assert_eq!(trial.check(), Err(Error::Clock));
}

#[test]
fn a_deadline_crossed_during_verification_is_refused() {
    let approved = Approved::new();
    // The first reading is the last good second. The next one is too late.
    for (step, reason) in [(1, Refusal::Issued), (-1, Refusal::Regressed)] {
        NOW.set(ISSUE + DAY - 1);
        STEP.set(step);
        assert_eq!(approved.admit(&approved.trial()), evidence(reason));
    }
}
