//! Refresh only the installed issuer set, independently of browsing.
use super::{BrowserTrust, Clock, Issuer, IssuerRecord, LOGS, fingerprint, seed::Seed};
use crate::{Error, Result};
use std::time::SystemTime;

const DAY: u64 = 86_400;
const MAX_FILE: usize = 4 << 20;

/// The broker maps these identities to fixed publisher endpoints. No
/// certificate URL or navigation input may participate in that mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecurityFile {
    Logs,
    Schema,
    Policy,
    Revocations([u8; 32]),
}

pub(super) struct Pins {
    pub logs: [u8; 32],
    pub schema: [u8; 32],
    pub policy: [u8; 32],
}

// These three independent pins identify the same reviewed release as
// maintenance/trial/review.py. A publisher change requires a policy update.
const REVIEW: Pins = Pins {
    logs: LOGS,
    schema: [
        0xec, 0x6b, 0xec, 0x17, 0xb6, 0xfe, 0x6b, 0x20, 0x88, 0xfd, 0x44, 0xfc, 0x07, 0x8b, 0x09,
        0x44, 0x9d, 0xa2, 0xbe, 0x0a, 0x4b, 0x08, 0x62, 0x02, 0xbf, 0x7d, 0x79, 0x5e, 0x43, 0x48,
        0x37, 0x32,
    ],
    policy: [
        0xc3, 0x9c, 0x8b, 0xfb, 0xc9, 0x57, 0xa4, 0xb6, 0xd7, 0x86, 0xbb, 0x26, 0x92, 0x2d, 0x08,
        0x2c, 0x33, 0x61, 0x55, 0xe5, 0xd3, 0xd8, 0xfb, 0x97, 0xf6, 0xc0, 0xbb, 0xcf, 0xcf, 0x97,
        0xf3, 0x1e,
    ],
};

impl BrowserTrust {
    /// The broker must hold its exclusive store lock throughout. Reserve
    /// the attempted second durably before DNS, even if the batch fails.
    /// Only persist the complete result after rechecking it at publication.
    pub fn refresh(
        current: &[u8],
        last_attempt: u64,
        reserve: impl FnOnce(u64) -> Result<()>,
        fetch: impl FnMut(SecurityFile) -> Result<Vec<u8>>,
    ) -> Result<Vec<u8>> {
        renew(
            current,
            last_attempt,
            REVIEW,
            SystemTime::now,
            reserve,
            fetch,
        )
    }
}

pub(super) fn renew(
    current: &[u8],
    last_attempt: u64,
    pins: Pins,
    wall: fn() -> SystemTime,
    reserve: impl FnOnce(u64) -> Result<()>,
    mut fetch: impl FnMut(SecurityFile) -> Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    let clock = Clock::new(wall);
    let second = || {
        clock
            .now()
            .map(|m| m.unix().as_secs())
            .map_err(|_| Error::Clock)
    };
    let old = Seed::parse(current)?;
    let started = second()?;
    old.dates(started)?;
    if last_attempt < old.started
        || started
            .checked_sub(last_attempt)
            .is_none_or(|age| age < DAY)
    {
        return Err(Error::Clock);
    }
    if fingerprint(old.logs) != pins.logs {
        return Err(Error::Certificate);
    }
    // The historical copy may have expired. Read its signed watermarks,
    // never use the old status as evidence for a new page.
    let prior = Issuer::set(&old.issuers)?;
    for record in &prior {
        record
            .status
            .fresh(record.fetched, old.checked)
            .map_err(|_| Error::Certificate)?;
    }
    reserve(started)?;
    let mut download = |file| {
        let time = second()?;
        let bytes = fetch(file)?;
        if bytes.is_empty() || bytes.len() > MAX_FILE {
            return Err(Error::Limit);
        }
        Ok((time, bytes))
    };
    let (fetched, logs) = download(SecurityFile::Logs)?;
    if fingerprint(&logs) != pins.logs
        || fingerprint(&download(SecurityFile::Schema)?.1) != pins.schema
        || fingerprint(&download(SecurityFile::Policy)?.1) != pins.policy
    {
        return Err(Error::Certificate);
    }
    let mut budget = super::MAX_LIST_BYTES;
    let mut lists = Vec::with_capacity(prior.len());
    for issuer in &prior {
        let copy = download(SecurityFile::Revocations(issuer.fingerprint))?;
        budget = budget.checked_sub(copy.1.len()).ok_or(Error::Limit)?;
        lists.push(copy);
    }
    let mut issuers: Vec<_> = old
        .issuers
        .iter()
        .zip(&lists)
        .map(|(issuer, (stamp, bytes))| IssuerRecord {
            list: bytes,
            list_sha256: fingerprint(bytes),
            fetched: *stamp,
            ..*issuer
        })
        .collect();
    let checked = second()?;
    let next = BrowserTrust::read(&logs, fetched, &issuers, pins.logs, wall)?;
    for (index, ((input, previous), installed)) in issuers
        .iter_mut()
        .zip(prior)
        .zip(&next.0.issuers)
        .enumerate()
    {
        let (before, after) = (previous.status, &installed.status);
        if after.number < before.number
            || after.issued < before.issued
            || (after.number == before.number
                && input.list_sha256 != old.issuers[index].list_sha256)
        {
            return Err(Error::Certificate);
        }
        input.floor = after.number;
    }
    let new = Seed {
        started,
        checked,
        fetched,
        logs: &logs,
        issuers,
    };
    new.dates(second()?)?;
    let bytes = new.encode()?;
    next.check()?;
    Ok(bytes)
}
