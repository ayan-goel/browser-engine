//! Disposable keys and signed lists exercise the same checks as a new site.
use super::*;
use crate::certificate::{
    Trust,
    status::crls::{
        fixtures::{Chain, DAY, ISSUE, LEAF, distribution, list},
        receipts::{Log, issue_for},
    },
    transparency::list::tests::build::{document, operator, usable},
};
use crate::wire::{message, vector};
use std::cell::Cell;
use std::time::{Duration, UNIX_EPOCH};

mod refresh;
mod scope;

thread_local! {
    static NOW: Cell<u64> = const { Cell::new(ISSUE) };
}

fn now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(NOW.get())
}

pub(crate) struct Site {
    chain: Chain,
    logs: [Log; 2],
    text: String,
    lists: [Vec<u8>; 2],
}

impl Site {
    pub(crate) fn new() -> Self {
        let chain = Chain::new();
        let logs = [Log::new(), Log::new()];
        let [first, second] = logs.each_ref().map(|log| usable(&log.spki));
        let text = document(&[operator("One", &[first]), operator("Two", &[second])]);
        let lists = [&chain.root, &chain.issuer].map(|ca| ca.current().der().to_vec());
        Self {
            chain,
            logs,
            text,
            lists,
        }
    }

    pub(crate) fn trust(&self) -> BrowserTrust {
        self.read(&self.records()).unwrap()
    }

    pub(crate) fn peer(&self, name: &str) -> (rcgen::CertifiedKey, CertificateDer<'static>, &[u8]) {
        let leaf = issue_for(&self.chain, &self.logs, vec![distribution()], name);
        (
            leaf,
            self.chain.issuer.cert.der().clone(),
            self.chain.root.cert.der(),
        )
    }

    fn records(&self) -> [IssuerRecord<'_>; 2] {
        let certs = [self.chain.root.cert.der(), self.chain.issuer.cert.der()];
        std::array::from_fn(|i| IssuerRecord {
            certificate: certs[i],
            certificate_sha256: fingerprint(certs[i]),
            list: &self.lists[i],
            list_sha256: fingerprint(&self.lists[i]),
            fetched: ISSUE,
            floor: [0; 20],
        })
    }

    fn read(&self, records: &[IssuerRecord<'_>]) -> Result<BrowserTrust> {
        let bytes = self.text.as_bytes();
        BrowserTrust::read(bytes, ISSUE, records, fingerprint(bytes), now)
    }

    fn validate(&self, trust: &BrowserTrust, host: &str, issued_to: &str) -> Result<()> {
        let mut identity = Identity::new(host, Trust::Browser(trust.clone()))?;
        identity.use_fixture_root(self.chain.root.cert.der());
        let (leaf, authority, _) = self.peer(issued_to);
        let mut entries = Vec::new();
        for der in [leaf.cert.der(), &authority] {
            entries.push(0);
            entries.extend(vector(der)?);
            entries.extend([0, 0]);
        }
        identity.validate(&message(0, &entries)?).map(|_| ())
    }
}

#[test]
fn each_address_needs_its_own_name_and_signed_receipts() {
    let site = Site::new();
    let trust = site.trust();
    for name in ["a.example.test", "b.example.test"] {
        site.validate(&trust, name, name).unwrap();
        assert_eq!(site.validate(&trust, name, "wrong.test"), Err(Error::Name));
    }
    let mut changed = site;
    changed.logs[0] = Log::new();
    assert_eq!(
        changed.validate(&trust, "a.test", "a.test"),
        Err(Error::Certificate)
    );
}

#[test]
fn a_page_cannot_bring_its_own_logs_or_issuers() {
    let site = Site::new();
    let records = site.records();
    assert!(BrowserTrust::load(site.text.as_bytes(), ISSUE, &records).is_err());
    let trust = site.read(&records).unwrap();
    let other = Site::new();
    assert!(other.validate(&trust, "a.test", "a.test").is_err());
    assert!(site.read(&[]).is_err());
    assert!(site.read(&[records[0], records[0]]).is_err());
    let partial = site.read(&records[..1]).unwrap();
    assert!(site.validate(&partial, "a.test", "a.test").is_err());
}

#[test]
fn untrusted_lists_and_rollback_fail_before_lookup() {
    let site = Site::new();
    for i in 0..2 {
        let mut records = site.records();
        records[i].floor[19] = 3;
        assert!(site.read(&records).is_err());
        let mut records = site.records();
        records[i].list_sha256[0] ^= 1;
        assert!(site.read(&records).is_err());
        let mut records = site.records();
        records[i].certificate_sha256[0] ^= 1;
        assert!(site.read(&records).is_err());
        let mut records = site.records();
        let mut forged = records[i].list.to_vec();
        *forged.last_mut().unwrap() ^= 1;
        records[i].list = &forged;
        records[i].list_sha256 = fingerprint(&forged);
        assert!(site.read(&records).is_err());
    }
}

#[test]
fn a_new_handshake_cannot_reuse_an_old_answer() {
    let mut site = Site::new();
    let trust = site.trust();
    site.validate(&trust, "one.test", "one.test").unwrap();
    NOW.set(ISSUE + DAY);
    assert!(trust.clone().check().is_err());
    assert!(site.validate(&trust, "two.test", "two.test").is_err());
    NOW.set(ISSUE);
    assert_eq!(trust.check(), Err(Error::Clock));
    site.lists[1] = site.chain.issuer.sign(list(LEAF)).der().to_vec();
    let revoked = site.read(&site.records()).unwrap();
    assert!(site.validate(&revoked, "one.test", "one.test").is_err());
}
