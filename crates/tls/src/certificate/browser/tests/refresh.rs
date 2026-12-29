//! Only synthetic publisher bytes and a controlled clock enter these cases.
use super::*;
use crate::certificate::browser::refresh::{Pins, SecurityFile, renew};
use crate::certificate::browser::seed::Seed;

mod expansion;
mod restart;

const DUE: u64 = ISSUE + DAY;
const SCHEMA: &[u8] = b"test schema";
const POLICY: &[u8] = b"test policy";

fn original(site: &Site) -> Vec<u8> {
    let seed = Seed {
        started: ISSUE,
        checked: ISSUE,
        fetched: ISSUE,
        logs: site.text.as_bytes(),
        issuers: site.records().to_vec(),
    };
    seed.encode().unwrap()
}

fn pins(site: &Site) -> Pins<'static> {
    Pins {
        catalog: &[],
        logs: fingerprint(site.text.as_bytes()),
        schema: fingerprint(SCHEMA),
        policy: fingerprint(POLICY),
    }
}

fn fetch(site: &Site, file: SecurityFile) -> Result<Vec<u8>> {
    match file {
        SecurityFile::Logs => Ok(site.text.as_bytes().to_vec()),
        SecurityFile::Schema => Ok(SCHEMA.to_vec()),
        SecurityFile::Policy => Ok(POLICY.to_vec()),
        SecurityFile::Revocations(id) => site
            .records()
            .iter()
            .find(|r| r.certificate_sha256 == id)
            .map(|r| r.list.to_vec())
            .ok_or(Error::Certificate),
    }
}

#[test]
fn attempts_are_reserved_before_io_and_failures_consume_the_day() {
    let site = Site::new();
    let old = original(&site);
    let last = Cell::new(ISSUE);
    let calls = Cell::new(0);
    let attempt = || {
        renew(
            &old,
            last.get(),
            pins(&site),
            now,
            |start| {
                last.set(start);
                Ok(())
            },
            |_| {
                assert_eq!(last.get(), DUE);
                calls.set(calls.get() + 1);
                Err(Error::Closed)
            },
        )
    };
    NOW.set(DUE - 1);
    assert!(attempt().is_err());
    assert_eq!(calls.get(), 0);
    NOW.set(DUE);
    assert_eq!(attempt().err(), Some(Error::Closed));
    assert_eq!(calls.get(), 1);
    NOW.set(DUE + 1);
    assert!(attempt().is_err());
    assert_eq!(calls.get(), 1);
    assert!(
        renew(
            &old,
            ISSUE,
            pins(&site),
            now,
            |_| Err(Error::Closed),
            |_| panic!("unreserved")
        )
        .is_err()
    );
}

#[test]
fn only_the_entire_pinned_set_can_replace_expired_data() {
    let site = Site::new();
    let old = original(&site);
    NOW.set(DUE);
    assert!(site.read(&site.records()).is_err());
    let update = |wrong| {
        renew(
            &old,
            ISSUE,
            pins(&site),
            now,
            |_| Ok(()),
            |file| {
                let mut bytes = fetch(&site, file)?;
                if Some(file) == wrong {
                    bytes[0] ^= 1;
                }
                Ok(bytes)
            },
        )
    };
    for file in [
        SecurityFile::Logs,
        SecurityFile::Policy,
        SecurityFile::Schema,
        SecurityFile::Revocations(site.records()[0].certificate_sha256),
        SecurityFile::Revocations(site.records()[1].certificate_sha256),
    ] {
        assert!(update(Some(file)).is_err());
    }
    let bytes = update(None).unwrap();
    let new = Seed::parse(&bytes).unwrap();
    assert_eq!(new.started, DUE);
    assert!(
        new.issuers
            .iter()
            .all(|r| r.fetched == DUE && r.floor[19] == 2)
    );
    let trust =
        BrowserTrust::read(new.logs, new.fetched, &new.issuers, pins(&site).logs, now).unwrap();
    site.validate(&trust, "other.test", "other.test").unwrap();
    NOW.set(DUE + DAY);
    assert!(trust.check().is_err());
}

#[test]
fn signed_rollback_and_reused_numbers_fail_but_new_revocations_take_effect() {
    let mut site = Site::new();
    let old = original(&site);
    NOW.set(DUE);
    for (number, older) in [(1u64, false), (2, false), (3, true), (3, false)] {
        let mut params = list(LEAF);
        params.crl_number = number.into();
        if older {
            params.this_update -= Duration::from_secs(1);
        }
        site.lists[1] = site.chain.issuer.sign(params).der().to_vec();
        let update = renew(
            &old,
            ISSUE,
            pins(&site),
            now,
            |_| Ok(()),
            |f| fetch(&site, f),
        );
        if number < 3 || older {
            assert!(update.is_err());
            continue;
        }
        let bytes = update.unwrap();
        let new = Seed::parse(&bytes).unwrap();
        assert_eq!(new.issuers[1].floor[19], 3);
        let trust =
            BrowserTrust::read(new.logs, new.fetched, &new.issuers, pins(&site).logs, now).unwrap();
        assert_eq!(
            site.validate(&trust, "other.test", "other.test"),
            Err(Error::Certificate)
        );
    }
}

#[test]
fn time_cannot_move_backward_or_expire_during_download() {
    let site = Site::new();
    let old = original(&site);
    for later in [DUE - 1, DUE + DAY] {
        NOW.set(DUE);
        let result = renew(
            &old,
            ISSUE,
            pins(&site),
            now,
            |_| Ok(()),
            |file| {
                NOW.set(later);
                fetch(&site, file)
            },
        );
        assert!(result.is_err());
    }
}
