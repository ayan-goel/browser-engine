use super::*;
use crate::certificate::browser::state::{SecurityState, record};

#[test]
fn failed_attempt_survives_a_restart_without_reviving_the_previous_batch() {
    let site = Site::new();
    let old = original(&site);
    let reserved = record(DUE, &old);
    let restore = |data: &[u8]| SecurityState::restore_at(&old, data, DUE, pins(&site).logs);
    let state = restore(&reserved).unwrap();
    assert_eq!(state.record(), reserved);
    assert!(state.trust().is_err());
    for index in [0, 7, 11, reserved.len() - 1] {
        let mut damaged = reserved.clone();
        damaged[index] ^= 1;
        assert!(restore(&damaged).is_err());
    }
    for length in [0, 1, 31, 32, 37, reserved.len() - 1] {
        assert!(restore(&reserved[..length]).is_err());
    }
    assert!(restore(&record(DUE + 1, &old)).is_err());
    assert!(restore(&record(ISSUE - 1, &old)).is_err());
}

#[test]
fn restart_checks_installed_authorities_and_rejects_corrupt_watermarks() {
    let site = Site::new();
    let old = original(&site);
    NOW.set(DUE);
    let fresh = renew(
        &old,
        ISSUE,
        pins(&site),
        now,
        |_| Ok(()),
        |file| fetch(&site, file),
    )
    .unwrap();
    let restore =
        |value: &[u8]| SecurityState::restore_at(&old, &record(DUE, value), DUE, pins(&site).logs);
    assert!(restore(&fresh).is_ok());
    let mut changed = Seed::parse(&fresh).unwrap();
    changed.issuers[0].floor[19] = 1;
    assert!(restore(&changed.encode().unwrap()).is_err());
    let mut changed = Seed::parse(&fresh).unwrap();
    changed.issuers.swap(0, 1);
    assert!(restore(&changed.encode().unwrap()).is_err());
    let mut changed = Seed::parse(&fresh).unwrap();
    changed.issuers.pop();
    assert!(restore(&changed.encode().unwrap()).is_err());
    let mut changed = Seed::parse(&fresh).unwrap();
    changed.started -= 1;
    assert!(restore(&changed.encode().unwrap()).is_err());
}

#[test]
fn expired_installation_retains_only_its_rollback_history() {
    use crate::certificate::browser::state::history;
    let site = Site::new();
    let bytes = original(&site);
    let mut seed = Seed::parse(&bytes).unwrap();
    for issuer in &mut seed.issuers {
        issuer.floor[19] = 2;
    }
    NOW.set(DUE);
    history(&seed, pins(&site).logs).unwrap();
    assert!(
        BrowserTrust::read(
            seed.logs,
            seed.fetched,
            &seed.issuers,
            pins(&site).logs,
            now
        )
        .is_err()
    );
    seed.checked = DUE;
    assert!(history(&seed, pins(&site).logs).is_err());
    seed.checked = ISSUE;
    seed.issuers[0].floor[19] = 1;
    assert!(history(&seed, pins(&site).logs).is_err());
}
