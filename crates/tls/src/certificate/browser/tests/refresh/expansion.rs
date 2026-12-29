//! A fresh signed batch is the only way to move beyond the original pair.
use super::*;
use crate::certificate::{
    browser::{
        refresh::INSTALLED,
        state::{SecurityState, record},
    },
    status::crls::fixtures::{Authority, ca},
};
use rcgen::KeyPair;

fn sibling(site: &Site, label: &str, serial: u64) -> Authority {
    let root = &site.chain.root;
    let key = KeyPair::generate().unwrap();
    let mut params = ca(label);
    params.serial_number = Some(serial.into());
    let cert = params.signed_by(&key, &root.cert, &root.key).unwrap();
    Authority { cert, key }
}

#[test]
fn installed_order_matches_the_five_reviewed_publishers() {
    for (bytes, role) in INSTALLED
        .iter()
        .zip(["rootca3", "e2m01", "e2m02", "e2m03", "e2m04"])
    {
        let (host, path) = SecurityFile::Revocations(fingerprint(bytes))
            .endpoint()
            .unwrap();
        assert_eq!(host, format!("crl.{role}.amazontrust.com"));
        assert_eq!(path, format!("/{role}.crl"));
    }
    assert_eq!(INSTALLED.len(), 5);
}

#[test]
fn upgrade_requires_both_new_lists_and_persists_their_floors() {
    let mut site = Site::new();
    let old = original(&site);
    let first = sibling(&site, "first", 11);
    let second = sibling(&site, "second", 12);
    let certs: [&[u8]; 4] = [
        site.chain.root.cert.der(),
        site.chain.issuer.cert.der(),
        first.cert.der(),
        second.cert.der(),
    ];
    let policy = || Pins {
        catalog: &certs,
        ..pins(&site)
    };
    let mut next = list(9);
    next.crl_number = 7u64.into();
    let additions = [first.current(), second.sign(next)];
    let update = |fail_at| {
        let mut calls = Vec::new();
        let reserved = Cell::new(false);
        let result = renew(
            &old,
            ISSUE,
            policy(),
            now,
            |at| {
                assert_eq!(at, DUE);
                reserved.set(true);
                Ok(())
            },
            |file| {
                assert!(reserved.get());
                if let SecurityFile::Revocations(pin) = file {
                    calls.push(pin);
                    if calls.len() == fail_at {
                        return Err(Error::Closed);
                    }
                    if let Some(i) = certs[2..].iter().position(|der| fingerprint(der) == pin) {
                        return Ok(additions[i].der().to_vec());
                    }
                }
                fetch(&site, file)
            },
        );
        (result, calls)
    };
    NOW.set(DUE - 1);
    let (early, files) = update(0);
    assert_eq!(early.err(), Some(Error::Clock));
    assert!(files.is_empty());
    NOW.set(DUE);
    for failure in [3, 4] {
        let (outcome, calls) = update(failure);
        assert_eq!(outcome.err(), Some(Error::Closed));
        assert_eq!(calls.len(), failure);
    }
    let (outcome, calls) = update(0);
    assert_eq!(calls, certs.map(fingerprint));
    let fresh = outcome.unwrap();
    let restore = |data: &[u8]| SecurityState::restore_at(&old, &record(DUE, data), DUE, policy());
    let restored = restore(&fresh).unwrap();
    assert_eq!(restored.record(), record(DUE, &fresh));
    let complete = Seed::parse(&fresh).unwrap();
    assert_eq!(complete.issuers[3].floor[19], 7);
    assert!(policy().additions(&complete).is_empty());
    for change in 0..5 {
        let mut bad = Seed::parse(&fresh).unwrap();
        match change {
            0 => {
                bad.issuers.pop();
            }
            1 => bad.issuers.swap(2, 3),
            2 => bad.issuers[3].floor[19] = 6,
            3 => {
                bad.issuers[2].list = bad.issuers[3].list;
                bad.issuers[2].list_sha256 = bad.issuers[3].list_sha256;
            }
            _ => bad.issuers.push(bad.issuers[2]),
        }
        assert!(restore(&bad.encode().unwrap()).is_err());
    }
    // On the next renewal even a correctly signed replacement must
    // respect the newly installed number. All four dates are advanced.
    NOW.set(DUE + DAY);
    let authorities = [&site.chain.root, &site.chain.issuer, &first, &second];
    for number in [6u64, 7, 8] {
        let outcome = renew(
            &fresh,
            DUE,
            policy(),
            now,
            |_| Ok(()),
            |file| {
                let SecurityFile::Revocations(pin) = file else {
                    return fetch(&site, file);
                };
                let index = certs
                    .iter()
                    .position(|der| fingerprint(der) == pin)
                    .unwrap();
                let mut params = list(9);
                params.this_update += Duration::from_secs(2 * DAY);
                params.next_update += Duration::from_secs(2 * DAY);
                params.crl_number = if index == 3 { number } else { 3 }.into();
                Ok(authorities[index].sign(params).der().to_vec())
            },
        );
        assert_eq!(outcome.is_ok(), number == 8);
    }
    NOW.set(DUE);
    // Compare equally fresh lists so only issuer coverage can explain refusal.
    let before = BrowserTrust::read(
        complete.logs,
        complete.fetched,
        &complete.issuers[..2],
        pins(&site).logs,
        now,
    )
    .unwrap();
    site.validate(&before, "a.test", "a.test").unwrap();
    let after = BrowserTrust::read(
        complete.logs,
        complete.fetched,
        &complete.issuers,
        pins(&site).logs,
        now,
    )
    .unwrap();
    site.chain.issuer = first;
    assert!(site.validate(&before, "a.test", "a.test").is_err());
    site.validate(&after, "a.test", "a.test").unwrap();
    assert!(site.validate(&after, "a.test", "b.test").is_err());
}
