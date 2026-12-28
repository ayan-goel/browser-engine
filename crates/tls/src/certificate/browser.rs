//! Reusable security data for the sandboxed broker (ADR 311).
use super::{
    Identity, Moment, admission,
    signed::{Clock, Refusal, scope},
    transparency::{
        Snapshot, Verified,
        list::{List, Revision},
    },
};
use crate::{Error, Result};
use ring::digest::{SHA256, digest};
use rustls_pki_types::CertificateDer;
use std::{sync::Arc, time::SystemTime};
use webpki::{EndEntityCert, VerifiedPath};

#[cfg(test)]
pub(crate) mod tests;

// Bound work even for a bundle with many tiny issuer records.
const MAX_ISSUERS: usize = 128;

// Match the independently reviewed CT release in maintenance/trial/review.py.
// A digest in a downloaded record can never select a different set of log keys.
const LOGS: [u8; 32] = [
    0xdb, 0x9e, 0x69, 0x9e, 0xe6, 0x9e, 0x15, 0x10, 0x64, 0x0d, 0xf2, 0xb6, 0xfb, 0x06, 0xd6, 0x76,
    0xb0, 0xbe, 0x47, 0xea, 0x12, 0xb3, 0x09, 0x48, 0x67, 0x6a, 0xb2, 0x43, 0x6a, 0xde, 0x13, 0x1a,
];
const REVISION: Revision = Revision {
    version: 525,
    asset_version: 33,
};
mod issuer;
mod seed;
use issuer::Issuer;
use issuer::IssuerRecord;

struct Store {
    clock: Clock,
    logs: Snapshot,
    issuers: Vec<Issuer>,
}

/// Only the pinned log reader can create this marker.
#[derive(Clone, Copy, Debug)]
pub(super) struct Checked(());

/// Immutable, shared by handshakes without retaining names or session keys.
#[derive(Clone)]
pub struct BrowserTrust(Arc<Store>);

fn fingerprint(bytes: &[u8]) -> [u8; 32] {
    digest(&SHA256, bytes).as_ref().try_into().unwrap()
}

impl BrowserTrust {
    /// Authenticate the private snapshot once, then check freshness on each use.
    /// The CT revision is fixed, so even a different valid JSON list cannot
    /// roll the browser back or substitute its own key for a known operator.
    fn load(logs: &[u8], fetched: u64, records: &[IssuerRecord<'_>]) -> Result<Self> {
        Self::read(logs, fetched, records, LOGS, SystemTime::now)
    }

    fn read(
        logs: &[u8],
        fetched: u64,
        records: &[IssuerRecord<'_>],
        pin: [u8; 32],
        now: fn() -> SystemTime,
    ) -> Result<Self> {
        let clock = Clock::new(now);
        clock.now().map_err(|_| Error::Clock)?;
        // Bound parsing and signature work independently of the storage layer.
        if logs.len() > 4 << 20
            || records.is_empty()
            || records.len() > MAX_ISSUERS
            || fingerprint(logs) != pin
        {
            return Err(Error::Certificate);
        }
        let list = List::read(logs, fetched).map_err(|_| Error::Certificate)?;
        if list.revision != REVISION {
            return Err(Error::Certificate);
        }
        let logs = list
            .snapshot(Verified::Browser(Checked(())))
            .map_err(|_| Error::Certificate)?;
        let mut issuers: Vec<Issuer> = Vec::new();
        let mut remaining = 16usize << 20;
        for record in records {
            remaining = remaining
                .checked_sub(record.list.len())
                .ok_or(Error::Limit)?;
            let issuer = Issuer::read(record).map_err(|_| Error::Certificate)?;
            // webpki uses the first matching list. Ambiguous names must never
            // let input order determine whether a revocation takes effect.
            if issuers
                .iter()
                .any(|other| other.status.list.issuer() == issuer.status.list.issuer())
            {
                return Err(Error::Certificate);
            }
            issuers.push(issuer);
        }
        let trust = Self(Arc::new(Store {
            clock,
            logs,
            issuers,
        }));
        trust.check()?;
        Ok(trust)
    }

    /// Call before DNS, including on redirects and subresources.
    pub fn check(&self) -> Result<()> {
        self.current().map(|_| ()).map_err(|reason| match reason {
            Refusal::Clock | Refusal::Regressed => Error::Clock,
            _ => Error::Certificate,
        })
    }

    fn current(&self) -> std::result::Result<Moment, Refusal> {
        let at = self.0.clock.now()?;
        let now = at.unix().as_secs();
        if !self.0.logs.fresh(now) {
            return Err(Refusal::Stale);
        }
        for issuer in &self.0.issuers {
            issuer.status.fresh(issuer.fetched, now)?;
        }
        Ok(at)
    }

    pub(super) fn admit(
        &self,
        identity: &Identity,
        cert: &EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
    ) -> std::result::Result<(), admission::Refusal> {
        let at = self.current()?;
        let lists: Vec<_> = self
            .0
            .issuers
            .iter()
            .map(|entry| &entry.status.list)
            .collect();
        identity.public_admission(cert, intermediates, at, &lists, Some(&self.0.logs))?;
        // Verification may cross an expiry boundary or a clock rollback.
        self.current()?;
        Ok(())
    }

    pub(super) fn covers(&self, path: &VerifiedPath<'_>) -> std::result::Result<(), webpki::Error> {
        let missing = webpki::Error::UnknownRevocationStatus;
        // Compare the path webpki actually selected. Extra certificates in
        // the peer's message cannot supply coverage for an absent issuer.
        let anchor = path.anchor();
        let records = &self.0.issuers;
        let root = records
            .iter()
            .find(|r| {
                r.identity.subject == anchor.subject
                    && r.identity.subject_public_key_info == anchor.subject_public_key_info
            })
            .ok_or(missing.clone())?;
        if root.scoped() {
            return Err(missing);
        }
        for (depth, ca) in path.intermediate_certificates().enumerate() {
            let pin = fingerprint(ca.der().as_ref());
            let record = records
                .iter()
                .find(|r| r.fingerprint == pin)
                .ok_or(missing.clone())?;
            if record.scoped()
                && (depth != 0 || scope::covers(path.end_entity().der().as_ref()).is_none())
            {
                return Err(missing);
            }
        }
        Ok(())
    }
}
