//! The signed Firefox security-state collection and its one complete
//! default-channel filter chain. Nothing here opens an attachment URL.
use super::{Error, Result, SHA256, SystemTime, UNIX_EPOCH, digest, verify_security_content};
use crate::certificate::transparency::list::json::Value;
use std::collections::BTreeSet;

mod canonical;
mod fields;
mod response;
use fields::{decode_hash, field, number, text};
#[cfg(test)]
mod tests;

const DAY_MS: u64 = 86_400_000;

pub struct Manifest {
    revision: u64,
    checked_at: u64,
    digest: [u8; 32],
    files: Vec<Attachment>,
}

#[derive(PartialEq, Eq)]
pub struct Attachment {
    id: String,
    effective: u64,
    location: String,
    bytes: usize,
    sha256: [u8; 32],
}

impl Attachment {
    pub fn location(&self) -> &str {
        &self.location
    }
    pub fn size(&self) -> usize {
        self.bytes
    }
}

fn hash(input: &[u8]) -> [u8; 32] {
    digest(&SHA256, input).as_ref().try_into().unwrap()
}

fn now_ms() -> Result<u64> {
    let now = SystemTime::now();
    crate::Moment::check(now)?;
    let time = now.duration_since(UNIX_EPOCH).map_err(|_| Error::Clock)?;
    time.as_millis().try_into().map_err(|_| Error::Clock)
}

impl Manifest {
    /// Authenticate every channel before selecting records. This lets no
    /// untrusted metadata decide which pieces of the collection are signed.
    pub fn verify(
        records: &[u8],
        revision: u64,
        signature: &[u8],
        chain: [&[u8]; 3],
    ) -> Result<Self> {
        let (records, body) = canonical::collection(records, revision)?;
        verify_security_content(&body, signature, chain)?;
        Self::checked(records, revision, hash(&body), now_ms()?)
    }

    fn checked(records: Vec<Value>, revision: u64, digest: [u8; 32], now: u64) -> Result<Self> {
        if revision > now {
            return Err(Error::Clock);
        }
        let mut chosen = Vec::new();
        for record in &records {
            if field(record, "channel").is_some() && text(record, "channel")? != "default" {
                continue;
            }
            let effective = number(record, "effectiveTimestamp")?;
            if effective > number(record, "last_modified")? || effective > now {
                return Err(Error::Clock);
            }
            chosen.push((effective, record));
        }
        chosen.sort_unstable_by_key(|r| r.0);
        let mut files: Vec<Attachment> = vec![];
        let mut locations = BTreeSet::new();
        // Reuse the total status-data ceiling. A signed declaration cannot
        // enlarge a worker allocation or the per-transfer wire limits.
        let mut remaining = crate::certificate::browser::MAX_LIST_BYTES;
        for (effective, record) in chosen {
            let incremental = field(record, "incremental");
            // Exactly one base and a single linear history. Sorting by
            // effective time forces gaps, forks and cycles to fail here.
            match (files.last(), incremental) {
                (None, Some(Value::Flag(false)))
                    if field(record, "parent").is_none() && now - effective < 45 * DAY_MS => {}
                (Some(last), Some(Value::Flag(true)))
                    if effective > last.effective && text(record, "parent")? == last.id => {}
                _ => return Err(Error::Unexpected),
            }
            let attachment = field(record, "attachment").ok_or(Error::Unexpected)?;
            let location = text(attachment, "location")?;
            let name = location
                .strip_prefix("security-state-workspace/cert-revocations/")
                .ok_or(Error::Name)?;
            if name.is_empty()
                || name.len() > 256
                || name.starts_with('.')
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
                || !locations.insert(location)
            {
                return Err(Error::Name);
            }
            let bytes = number(attachment, "size")?
                .try_into()
                .map_err(|_| Error::Length)?;
            remaining = remaining.checked_sub(bytes).ok_or(Error::Limit)?;
            files.push(Attachment {
                id: text(record, "id")?.to_owned(),
                effective,
                location: location.to_owned(),
                bytes,
                sha256: decode_hash(text(attachment, "hash")?)?,
            });
        }
        let set = Self {
            revision,
            checked_at: now,
            digest,
            files,
        };
        set.fresh(now)?;
        Ok(set)
    }

    pub fn files(&self) -> &[Attachment] {
        &self.files
    }

    /// Caller must also retain the authenticated prior manifest across
    /// restarts. Reusing an id cannot replace a prior attachment.
    pub fn follows(&self, previous: &Self) -> bool {
        if self.revision < previous.revision || self.checked_at < previous.checked_at {
            return false;
        }
        if self.revision == previous.revision {
            return self.digest == previous.digest;
        }
        // An existing base can only be extended. A new base must
        // supersede the prior last delta without recycling any ids.
        self.files.starts_with(&previous.files)
            || (self.files[0].effective > previous.files.last().unwrap().effective
                && self
                    .files
                    .iter()
                    .all(|f| previous.files.iter().all(|old| old.id != f.id)))
    }

    fn fresh(&self, now: u64) -> Result<()> {
        let latest = self.files.last().ok_or(Error::Unexpected)?;
        if self.checked_at > now
            || self.revision > now
            || now
                .checked_sub(self.files[0].effective)
                .is_none_or(|age| age >= 45 * DAY_MS)
            || now
                .checked_sub(latest.effective)
                .is_none_or(|age| age >= DAY_MS)
        {
            return Err(Error::Clock);
        }
        Ok(())
    }

    /// Compare the complete sequence, including all deltas. Never
    /// accept a prefix, even if that prefix alone reports a good leaf.
    pub fn check_files(&self, bytes: &[&[u8]]) -> Result<()> {
        let start = now_ms()?;
        self.fresh(start)?;
        self.match_files(bytes)?;
        let end = now_ms()?;
        if end < start {
            return Err(Error::Clock);
        }
        self.fresh(end)
    }

    fn match_files(&self, bytes: &[&[u8]]) -> Result<()> {
        if bytes.len() != self.files.len() {
            return Err(Error::Length);
        }
        for (file, body) in self.files.iter().zip(bytes) {
            if body.len() != file.bytes || hash(body) != file.sha256 {
                return Err(Error::Certificate);
            }
        }
        Ok(())
    }
}
