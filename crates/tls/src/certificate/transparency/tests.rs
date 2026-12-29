//! Offline checks on pinned and synthetic certificates. The two pinned leaves
//! and their log keys are the same files the OpenSSL reference verifies.
pub(in super::super) use super::snapshot::{Entry, State, Verified};
use super::{snapshot::*, *};
use rustls_pki_types::CertificateDer;
use webpki::EndEntityCert;

mod amazon;
mod framing;
mod logs;
mod mutations;
mod policy;
mod query;
mod vector;

/// One leaf with the issuer, receipts and clock the OpenSSL reference uses.
pub(in super::super) struct Pinned {
    pub leaf: &'static [u8],
    pub issuer: &'static [u8],
    pub keys: &'static str,
    pub at: u64,
}

pub(in super::super) const AMAZON: Pinned = Pinned {
    leaf: include_bytes!("../../../tests/chains/amazon/valid.rootca3.demo.amazontrust.com.cer"),
    issuer: include_bytes!("../../../tests/chains/amazon/e2m03.cer"),
    keys: include_str!("../../../tests/receipts/amazon.cnf"),
    at: 1_740_304_936,
};

pub(in super::super) const VECTOR: Pinned = Pinned {
    leaf: include_bytes!("../../../tests/receipts/leaf.der"),
    issuer: include_bytes!("../../../tests/receipts/issuer.der"),
    keys: include_str!("../../../tests/receipts/vector.cnf"),
    // 2027-01-02 00:00:00 UTC.
    at: 1_798_848_000,
};

pub(in super::super) fn spki(der: &[u8]) -> SubjectPublicKeyInfoDer<'static> {
    let der = CertificateDer::from(der);
    EndEntityCert::try_from(&der)
        .unwrap()
        .subject_public_key_info()
}

impl Pinned {
    /// Every key becomes a usable log with its own operator. These states are
    /// authored for the tests. The pinned files authenticate none of them.
    pub fn snapshot(&self) -> Snapshot {
        self.snapshot_at(self.at)
    }

    pub fn snapshot_at(&self, fetched: u64) -> Snapshot {
        self.build(fetched, |_, _| {})
    }

    pub fn with(&self, change: impl Fn(usize, &mut Entry<'_>)) -> Snapshot {
        self.build(self.at, change)
    }

    fn build(&self, fetched: u64, change: impl Fn(usize, &mut Entry<'_>)) -> Snapshot {
        let keys = config(self.keys);
        let mut entries: Vec<_> = keys.iter().map(|key| usable(key)).collect();
        for (index, entry) in entries.iter_mut().enumerate() {
            entry.operator = Some(index as u16);
            change(index, entry);
        }
        Snapshot::new(&entries, fetched, Verified::Fixture).unwrap()
    }

    pub fn count(&self, leaf: &[u8], snapshot: &Snapshot, now: u64) -> Result<usize, Failure> {
        let precert = precert::rebuild(leaf)?;
        let issuer = digest(&SHA256, spki(self.issuer).as_ref());
        authenticate(&precert, issuer.as_ref(), snapshot, now).map(|logs| logs.len())
    }
}

pub(super) fn usable(spki: &[u8]) -> Entry<'_> {
    Entry {
        spki,
        operator: Some(0),
        state: State::Usable,
        expiry: None,
    }
}

/// Reads the log keys from the OpenSSL configuration, so both verifiers use
/// the same bytes and no second transcription can drift.
pub(in super::super) fn config(text: &str) -> Vec<Vec<u8>> {
    text.lines()
        .filter_map(|line| line.strip_prefix("key = "))
        .map(base64)
        .collect()
}

fn base64(text: &str) -> Vec<u8> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    for group in text.as_bytes().chunks(4) {
        let digits: Vec<_> = group.iter().filter(|&&byte| byte != b'=').collect();
        let bits = digits.iter().fold(0u32, |bits, &digit| {
            bits << 6 | ALPHABET.iter().position(|entry| entry == digit).unwrap() as u32
        });
        let bits = bits << (6 * (4 - digits.len()));
        out.extend(&bits.to_be_bytes()[1..digits.len()]);
    }
    out
}
