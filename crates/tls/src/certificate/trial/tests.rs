//! A synthetic page, chain, list and pair of CRLs. Keys last for one test.
use super::material::{Issuer, Logs, Material, REVIEWED};
use super::*;
use crate::certificate::{
    Trust,
    status::crls::{
        fixtures::{Chain, DAY, INTERMEDIATE, ISSUE, LEAF, list as revoking},
        receipts::{Log, issue},
    },
    transparency::{
        Failure,
        list::{Revision, tests::build::*},
    },
};
use rcgen::CertifiedKey;
use std::{cell::Cell, time::Duration};

mod authority;
mod bundle;
mod clock;
mod coverage;
mod lists;
mod scope;

thread_local! {
    // Each test runs on its own thread, so these never mix.
    static NOW: Cell<u64> = const { Cell::new(ISSUE) };
    static STEP: Cell<i64> = const { Cell::new(0) };
}

fn supplied() -> SystemTime {
    let now = NOW.get();
    NOW.set(now.saturating_add_signed(STEP.get()));
    UNIX_EPOCH + Duration::from_secs(now)
}

/// Everything one approved load would need.
pub(crate) struct Approved {
    pub leaf: CertifiedKey,
    chain: Chain,
    logs: [Log; 2],
}

fn pin(bytes: &[u8]) -> [u8; 32] {
    digest(&SHA256, bytes).as_ref().try_into().unwrap()
}

/// Compiled evidence is static. A test leaks its few kilobytes instead.
fn leak(bytes: &[u8]) -> &'static [u8] {
    Box::leak(bytes.into())
}

fn numbered(number: u8) -> [u8; 20] {
    let mut floor = [0; 20];
    floor[19] = number;
    floor
}

fn issuer(certificate: &[u8], list: &[u8]) -> Issuer {
    Issuer {
        certificate: leak(certificate),
        certificate_sha256: pin(certificate),
        list: leak(list),
        list_sha256: pin(list),
        fetched: ISSUE,
        // The fixture lists carry number two.
        floor: numbered(2),
    }
}

fn logs(text: &str) -> Logs {
    Logs {
        bytes: leak(text.as_bytes()),
        sha256: pin(text.as_bytes()),
        fetched: ISSUE,
        floor: Revision {
            version: 525,
            asset_version: 33,
        },
    }
}

impl Approved {
    pub fn new() -> Self {
        let chain = Chain::new();
        let logs = [Log::new(), Log::new()];
        let leaf = issue(&chain, &logs);
        Self { leaf, chain, logs }
    }

    pub fn instant() -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(ISSUE)
    }

    pub fn root(&self) -> &[u8] {
        self.chain.root.cert.der()
    }

    /// The certificates the peer sends.
    pub fn presented(&self) -> Vec<CertificateDer<'static>> {
        vec![
            self.leaf.cert.der().clone(),
            self.chain.issuer.cert.der().clone(),
        ]
    }

    pub fn trial(&self) -> Trial {
        Trial::with(self.material(), supplied)
    }

    fn material(&self) -> Material {
        let [first, second] = self.logs.each_ref().map(|log| usable(&log.spki));
        let Chain {
            root,
            issuer: authority,
            ..
        } = &self.chain;
        Material {
            host: "fixture.test",
            path: "/read",
            logs: logs(&document(&[
                operator("One", &[first]),
                operator("Two", &[second]),
            ])),
            issuers: [
                issuer(root.cert.der(), root.current().der()),
                issuer(authority.cert.der(), authority.current().der()),
            ],
        }
    }

    /// Judges the presented chain through the trial, as the handshake does.
    fn admit(&self, trial: &Trial) -> std::result::Result<(), admission::Refusal> {
        self.admit_chain(trial, &self.presented())
    }

    fn admit_chain(
        &self,
        trial: &Trial,
        chain: &[CertificateDer<'_>],
    ) -> std::result::Result<(), admission::Refusal> {
        let mut identity = Identity::new("fixture.test", Trust::Trial(trial.clone())).unwrap();
        identity.use_fixture_root(self.root());
        let leaf = EndEntityCert::try_from(&chain[0]).unwrap();
        identity.admit(&leaf, &chain[1..])
    }

    /// Changes the approved bundle and judges the same good chain.
    fn after(
        &self,
        change: impl FnOnce(&mut Material),
    ) -> std::result::Result<(), admission::Refusal> {
        let mut material = self.material();
        change(&mut material);
        self.admit(&Trial::with(material, supplied))
    }
}

fn evidence(reason: Refusal) -> std::result::Result<(), admission::Refusal> {
    Err(admission::Refusal::Evidence(reason))
}

#[test]
fn complete_evidence_admits_only_through_the_trial() {
    let approved = Approved::new();
    let trial = approved.trial();
    assert_eq!(trial.check(), Ok(()));
    assert_eq!(approved.admit(&trial), Ok(()));
    assert_eq!((trial.host(), trial.path()), ("fixture.test", "/read"));
}

#[test]
fn nothing_is_reviewed_so_no_bundle_opens() {
    assert!(REVIEWED.is_none());
    assert_eq!(Trial::open(supplied).err(), Some(Error::Certificate));
}
