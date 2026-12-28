//! One complete check of the compiled bundle at one clock reading.

use super::super::{
    Moment,
    transparency::{
        Snapshot, Verified,
        list::{List, Refusal as Defect},
    },
};
use super::{Checked, Refusal, crl, crl::Status, material::Material};
use ring::digest::{SHA256, digest};
use rustls_pki_types::CertificateDer;
use webpki::EndEntityCert;

const DAY: u64 = 86_400;
// ADR 238 counts from our own fetch. Every limit here expires at equality.
const MAX_LIST_AGE: u64 = 7 * DAY;

pub(super) struct Evidence {
    pub at: Moment,
    pub logs: Snapshot,
    pub status: [Status; 2],
    fetched: u64,
    /// When each revocation list was fetched, in the order of `status`.
    listed: [u64; 2],
}

impl Evidence {
    pub fn read(material: &Material, at: Moment) -> Result<Self, Refusal> {
        // Compare every digest before parsing any of the bytes.
        intact(material.logs.bytes, &material.logs.sha256)?;
        for issuer in &material.issuers {
            intact(issuer.certificate, &issuer.certificate_sha256)?;
            intact(issuer.list, &issuer.list_sha256)?;
        }
        let list = List::read(material.logs.bytes, material.logs.fetched)?;
        if !list.revision.reaches(material.logs.floor) {
            return Err(Refusal::Version);
        }
        let [root, authority] = &material.issuers;
        let status = [status(root)?, status(authority)?];
        // webpki consults only the first list that applies. Two lists from
        // one name would leave the other issuer without any status.
        if status[0].list.issuing_distribution_point().is_some()
            || status[0].list.issuer() == status[1].list.issuer()
        {
            return Err(Refusal::Scope);
        }
        let evidence = Self {
            at,
            logs: list.snapshot(Verified::Trial(Checked(())))?,
            status,
            fetched: material.logs.fetched,
            listed: [root.fetched, authority.fetched],
        };
        evidence.fresh(at)?;
        Ok(evidence)
    }

    /// Date arithmetic only. Repeat it after slow work, because signature
    /// checks can take long enough for a deadline to pass.
    pub fn fresh(&self, at: Moment) -> Result<(), Refusal> {
        let now = at.unix().as_secs();
        let within = |since: u64, limit| now.checked_sub(since).is_some_and(|age| age < limit);
        if !within(self.fetched, MAX_LIST_AGE) {
            return Err(Refusal::Stale);
        }
        for (status, fetched) in self.status.iter().zip(self.listed) {
            // ADR 258: an issuer's list counts until its own signed expiry,
            // but only as a copy that we fetched within the last day.
            if now < status.issued || now >= status.expires || !within(fetched, DAY) {
                return Err(Refusal::Issued);
            }
        }
        Ok(())
    }
}

fn status(issuer: &super::material::Issuer) -> Result<Status, Refusal> {
    let der = CertificateDer::from(issuer.certificate);
    let certificate = EndEntityCert::try_from(&der).map_err(|_| Refusal::Status)?;
    let status = crl::read(issuer.list, &certificate)?;
    if status.number < issuer.floor {
        return Err(Refusal::Number);
    }
    Ok(status)
}

fn intact(bytes: &[u8], pin: &[u8; 32]) -> Result<(), Refusal> {
    if digest(&SHA256, bytes).as_ref() == pin {
        Ok(())
    } else {
        Err(Refusal::Changed)
    }
}

impl From<Defect> for Refusal {
    fn from(defect: Defect) -> Self {
        Self::List(defect)
    }
}
