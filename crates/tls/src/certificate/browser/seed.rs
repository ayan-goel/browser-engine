//! Bounded import of the signed network child's initial security data.
//! The format has no URLs, user input, lookup commands or selectable roots.
use super::{BrowserTrust, IssuerRecord};
use crate::{Error, Result, wire::Reader};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) struct Seed<'a> {
    pub(super) started: u64,
    pub(super) checked: u64,
    pub(super) fetched: u64,
    pub(super) logs: &'a [u8],
    pub(super) issuers: Vec<IssuerRecord<'a>>,
}

fn fixed<const N: usize>(input: &mut Reader<'_>) -> Result<[u8; N]> {
    input.take(N)?.try_into().map_err(|_| Error::Length)
}

fn second(input: &mut Reader<'_>) -> Result<u64> {
    Ok(u64::from_be_bytes(fixed(input)?))
}

impl<'a> Seed<'a> {
    pub(super) fn parse(bytes: &'a [u8]) -> Result<Self> {
        let mut input = Reader(bytes);
        if input.take(4)? != b"BET\x01" {
            return Err(Error::Unexpected);
        }
        let started = second(&mut input)?;
        let checked = second(&mut input)?;
        let fetched = second(&mut input)?;
        let logs = input.long_vector()?;
        let count = usize::from(input.short()?);
        // Never let a corrupt count dictate an unbounded allocation.
        if !(1..=super::MAX_ISSUERS).contains(&count) {
            return Err(Error::Limit);
        }
        let mut issuers = Vec::with_capacity(count);
        for _ in 0..count {
            issuers.push(IssuerRecord {
                fetched: second(&mut input)?,
                floor: fixed(&mut input)?,
                certificate_sha256: fixed(&mut input)?,
                list_sha256: fixed(&mut input)?,
                certificate: input.vector()?,
                list: input.long_vector()?,
            });
        }
        input.finish()?;
        Ok(Self {
            started,
            checked,
            fetched,
            logs,
            issuers,
        })
    }

    /// Emit the same bounded form as the offline importer. A new list
    /// records its own authenticated number as the next rollback floor.
    pub(super) fn encode(&self) -> Result<Vec<u8>> {
        fn long(out: &mut Vec<u8>, body: &[u8]) -> Result<()> {
            if body.is_empty() || body.len() > 4 << 20 {
                return Err(Error::Limit);
            }
            out.extend(&(body.len() as u32).to_be_bytes()[1..]);
            out.extend(body);
            Ok(())
        }
        let mut out = b"BET\x01".to_vec();
        for value in [self.started, self.checked, self.fetched] {
            out.extend(value.to_be_bytes());
        }
        long(&mut out, self.logs)?;
        let count = u16::try_from(self.issuers.len()).map_err(|_| Error::Limit)?;
        out.extend(count.to_be_bytes());
        for issuer in &self.issuers {
            out.extend(issuer.fetched.to_be_bytes());
            out.extend(issuer.floor);
            out.extend(issuer.certificate_sha256);
            out.extend(issuer.list_sha256);
            out.extend(crate::wire::vector(issuer.certificate)?);
            long(&mut out, issuer.list)?;
        }
        Ok(out)
    }

    pub(super) fn dates(&self, now: u64) -> Result<()> {
        // A later failed attempt, a future check or a date copied from
        // a different batch must never revive old security data.
        let batch = self.started..=self.checked;
        if self.started == 0
            || self.checked > now
            || !batch.contains(&self.fetched)
            || self
                .issuers
                .iter()
                .any(|record| !batch.contains(&record.fetched))
        {
            return Err(Error::Clock);
        }
        Ok(())
    }
}

impl BrowserTrust {
    /// Only accept an authenticated application resource here. Its signature
    /// protects the local fetch times and rollback floors. All certificate
    /// and log checks still run independently of application signing.
    pub fn from_seed(bytes: &[u8]) -> Result<Self> {
        let seed = Seed::parse(bytes)?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Error::Clock)?;
        seed.dates(now.as_secs())?;
        let trust = Self::load(seed.logs, seed.fetched, &seed.issuers)?;
        if trust
            .current()
            .map_err(|_| Error::Certificate)?
            .unix()
            .as_secs()
            < now.as_secs()
        {
            return Err(Error::Clock);
        }
        Ok(trust)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<u8> {
        let mut raw = b"BET\x01".to_vec();
        for second in [100u64, 104, 101] {
            raw.extend(second.to_be_bytes());
        }
        raw.extend(b"\0\0\x02{}\0\x01");
        raw.extend(102u64.to_be_bytes());
        raw.extend([1; 20]);
        raw.extend([2; 32]);
        raw.extend([3; 32]);
        raw.extend(b"\0\x02ca\0\0\x03crl");
        raw
    }

    #[test]
    fn reject_truncation_trailing_data_unknown_version_and_large_count() {
        let raw = example();
        for end in 0..raw.len() {
            assert!(Seed::parse(&raw[..end]).is_err());
        }
        let seed = Seed::parse(&raw).unwrap();
        assert_eq!(seed.logs, b"{}");
        assert_eq!(seed.issuers[0].list, b"crl");
        assert_eq!(seed.issuers[0].certificate, b"ca");
        assert_eq!(seed.issuers[0].floor, [1; 20]);
        assert_eq!(seed.issuers[0].certificate_sha256, [2; 32]);
        assert_eq!(seed.issuers[0].list_sha256, [3; 32]);
        assert!(BrowserTrust::from_seed(&raw).is_err());
        for index in [3, 33] {
            let mut changed = raw.clone();
            changed[index] = 255;
            assert!(Seed::parse(&changed).is_err());
        }
        assert!(Seed::parse(&[raw, vec![0]].concat()).is_err());
    }

    #[test]
    fn all_fetches_belong_to_one_completed_batch() {
        let raw = example();
        let mut seed = Seed::parse(&raw).unwrap();
        assert!(seed.dates(104).is_ok());
        assert!(seed.dates(103).is_err());
        seed.started = 102;
        assert!(seed.dates(104).is_err());
        seed.started = 100;
        seed.issuers[0].fetched = 105;
        assert!(seed.dates(105).is_err());
    }
}
