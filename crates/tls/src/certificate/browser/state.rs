//! The broker keeps the most recent attempt with the last complete batch.
//! Nothing in this record identifies a visited site.
use super::refresh::{Pins, REVIEW};
use super::{BrowserTrust, Issuer, LOGS, SecurityFile, fingerprint, seed::Seed};
use crate::{Error, Result};
use std::time::{SystemTime, UNIX_EPOCH};

/// The service serializes updates under a directory lock. A record
/// represents only this installation's pinned issuer set.
pub struct SecurityState {
    last: u64,
    snapshot: Vec<u8>,
}

fn now() -> Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Clock)?
        .as_secs())
}

impl SecurityState {
    /// The signed installer supplies the original bytes even after expiry.
    /// A missing record in an existing installation must never call this.
    pub fn install(original: &[u8]) -> Result<Self> {
        let initial = Seed::parse(original)?;
        initial.dates(now()?)?;
        history(&initial, LOGS)?;
        for record in &initial.issuers {
            SecurityFile::Revocations(record.certificate_sha256).endpoint()?;
        }
        Ok(Self {
            last: initial.started,
            snapshot: original.to_vec(),
        })
    }

    /// The directory protects local timestamps. The checksum catches torn
    /// records. Only the verified issuer signatures and pinned logs establish
    /// status, and later sets must still match the installed authorities.
    pub fn restore(original: &[u8], bytes: &[u8]) -> Result<Self> {
        Self::restore_at(original, bytes, now()?, REVIEW)
    }

    pub(super) fn restore_at(
        original: &[u8],
        bytes: &[u8],
        current_date: u64,
        pins: Pins<'_>,
    ) -> Result<Self> {
        let (record, checksum) = bytes
            .split_at_checked(bytes.len().checked_sub(32).ok_or(Error::Length)?)
            .ok_or(Error::Length)?;
        if fingerprint(record) != checksum {
            return Err(Error::Certificate);
        }
        let (stamp, current) = record.split_at_checked(8).ok_or(Error::Length)?;
        let last = u64::from_be_bytes(stamp.try_into().map_err(|_| Error::Length)?);
        let seed = Seed::parse(original)?;
        seed.dates(current_date)?;
        let data = Seed::parse(current)?;
        data.dates(current_date)?;
        if last < data.started || last > current_date || data.started < seed.started {
            return Err(Error::Clock);
        }
        if current != original {
            verify_replacement(&seed, &data, pins)?;
        }
        Ok(Self {
            last,
            snapshot: current.to_vec(),
        })
    }

    pub fn record(&self) -> Vec<u8> {
        record(self.last, &self.snapshot)
    }

    /// A failed refresh leaves the older bytes solely as a rollback floor.
    pub fn trust(&self) -> Result<BrowserTrust> {
        if Seed::parse(&self.snapshot)?.started != self.last {
            return Err(Error::Certificate);
        }
        BrowserTrust::from_seed(&self.snapshot)
    }

    /// Consume this state so even an interrupted publication requires
    /// reopening under the lock and recovering the durable reservation.
    pub fn renew(
        self,
        reserve: impl FnOnce(&[u8]) -> Result<()>,
        fetch: impl FnMut(SecurityFile) -> Result<Vec<u8>>,
    ) -> Result<Self> {
        let snapshot = BrowserTrust::refresh(
            &self.snapshot,
            self.last,
            |at| reserve(&record(at, &self.snapshot)),
            fetch,
        )?;
        Self::install(&snapshot)
    }
}

pub(super) fn record(last: u64, snapshot: &[u8]) -> Vec<u8> {
    let mut bytes = last.to_be_bytes().to_vec();
    bytes.extend(snapshot);
    bytes.extend(fingerprint(&bytes));
    bytes
}

fn verify_replacement(old: &Seed<'_>, new: &Seed<'_>, pins: Pins<'_>) -> Result<()> {
    if new
        .started
        .checked_sub(old.started)
        .is_none_or(|age| age < 86_400)
        || new.started < old.checked
        || fingerprint(old.logs) != pins.logs
        || fingerprint(new.logs) != pins.logs
    {
        return Err(Error::Certificate);
    }
    // Older installations may already have renewed the original pair.
    // A larger record must append every compiled addition in order.
    let extra = new
        .issuers
        .get(old.issuers.len()..)
        .ok_or(Error::Certificate)?;
    if !extra.is_empty()
        && !extra
            .iter()
            .map(|r| r.certificate)
            .eq(pins.additions(old).iter().copied())
    {
        return Err(Error::Certificate);
    }
    let before = Issuer::set(&old.issuers)?;
    let after = Issuer::set(&new.issuers)?;
    for (index, issuer) in after.iter().enumerate() {
        let later = &new.issuers[index];
        issuer
            .status
            .fresh(later.fetched, new.checked)
            .map_err(|_| Error::Certificate)?;
        if later.floor != issuer.status.number {
            return Err(Error::Certificate);
        }
        if let Some(previous) = before.get(index) {
            if previous.fingerprint != issuer.fingerprint
                || !issuer.succeeds(previous, old.issuers[index].list_sha256, later.list_sha256)
            {
                return Err(Error::Certificate);
            }
        }
    }
    Ok(())
}

/// This validation deliberately returns no handshake capability. A past
/// signature establishes the floor for renewal, never present permission.
pub(super) fn history(seed: &Seed<'_>, pin: [u8; 32]) -> Result<()> {
    let verified = super::reviewed_logs(seed.logs, seed.fetched, pin)?;
    if !verified.fresh(seed.checked) {
        return Err(Error::Certificate);
    }
    let issuers = Issuer::set(&seed.issuers)?;
    for (record, issuer) in seed.issuers.iter().zip(issuers) {
        if record.floor != issuer.status.number {
            return Err(Error::Certificate);
        }
        issuer
            .status
            .fresh(record.fetched, seed.checked)
            .map_err(|_| Error::Certificate)?;
    }
    Ok(())
}
