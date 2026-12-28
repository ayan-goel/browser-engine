//! Join strict revocation and embedded receipts on one synthetic path.
use super::fixtures::*;
use crate::certificate::{
    Identity, Moment, Trust,
    admission::Refusal,
    transparency::{Failure, Snapshot, tests as fixture},
};
use crate::wire::{message, vector};
use fixture::{Entry, State, Verified};
use rcgen::{CertificateParams, CertifiedKey, CustomExtension, KeyPair, date_time_ymd};
use ring::{
    digest::{SHA256, digest},
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair as _},
};
use std::time::{Duration, UNIX_EPOCH};
use webpki::{BorrowedCertRevocationList, CertRevocationList, EndEntityCert, Error};

const RECEIPTS: &[u64] = &[1, 3, 6, 1, 4, 1, 11129, 2, 4, 2];

pub(in crate::certificate) struct Log {
    key: EcdsaKeyPair,
    pub spki: Vec<u8>,
}

impl Log {
    pub fn new() -> Self {
        let rng = SystemRandom::new();
        let algorithm = &ECDSA_P256_SHA256_ASN1_SIGNING;
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(algorithm, &rng).unwrap();
        let key = EcdsaKeyPair::from_pkcs8(algorithm, pkcs8.as_ref(), &rng).unwrap();
        // Reuse the fixed P-256 SPKI header of a pinned log.
        let mut spki = fixture::config(fixture::VECTOR.keys).swap_remove(0);
        spki[26..].copy_from_slice(key.public_key().as_ref());
        Self { key, spki }
    }

    fn receipt(&self, issuer: &[u8], tbs: &[u8]) -> Vec<u8> {
        // Assemble the signed input here instead of through the verifier.
        let issued = ((ISSUE - DAY) * 1000).to_be_bytes();
        let mut signed = [&[0, 0][..], &issued, &[0, 1], issuer, &[0]].concat();
        signed.extend(vector(tbs).unwrap());
        signed.extend([0, 0]);
        let proof = self.key.sign(&SystemRandom::new(), &signed).unwrap();
        let id = digest(&SHA256, &self.spki);
        let head = [&[0][..], id.as_ref(), &issued, &[0, 0, 4, 3]].concat();
        [head, vector(proof.as_ref()).unwrap()].concat()
    }
}

/// Issues the same leaf twice, first without receipts to obtain the bytes
/// that the logs sign and then with their receipts embedded.
pub(in crate::certificate) fn issue(chain: &Chain, logs: &[Log]) -> CertifiedKey {
    issue_with_points(chain, logs, vec![distribution()])
}

pub(in crate::certificate) fn issue_with_points(
    chain: &Chain,
    logs: &[Log],
    points: Vec<rcgen::CrlDistributionPoint>,
) -> CertifiedKey {
    issue_for(chain, logs, points, "fixture.test")
}

pub(in crate::certificate) fn issue_for(
    chain: &Chain,
    logs: &[Log],
    points: Vec<rcgen::CrlDistributionPoint>,
    name: &str,
) -> CertifiedKey {
    let mut params = CertificateParams::new(vec![name.into()]).unwrap();
    params.serial_number = Some(LEAF.into());
    params.crl_distribution_points = points;
    params.not_before = date_time_ymd(2027, 1, 1);
    params.not_after = date_time_ymd(2027, 3, 1);
    let key = KeyPair::generate().unwrap();
    let sign = |params: CertificateParams| {
        let issuer = &chain.issuer;
        params.signed_by(&key, &issuer.cert, &issuer.key).unwrap()
    };
    let plain = sign(params.clone());
    // Omitting a distribution point can shorten the synthetic TBS
    // header. Sign the original full element in either length encoding.
    let der = plain.der().as_ref();
    assert_eq!(der[1], 0x82);
    let end = match der[5] {
        0x81 => 7 + usize::from(der[6]),
        0x82 => 8 + usize::from(u16::from_be_bytes([der[6], der[7]])),
        _ => panic!("unexpected synthetic TBS length"),
    };
    let tbs = &der[4..end];
    let issuer = digest(&SHA256, fixture::spki(chain.issuer.cert.der()).as_ref());
    let entries: Vec<u8> = logs
        .iter()
        .flat_map(|log| vector(&log.receipt(issuer.as_ref(), tbs)).unwrap())
        .collect();
    let list = vector(&entries).unwrap();
    let mut value = vec![4, 0x81, u8::try_from(list.len()).unwrap()];
    value.extend(list);
    params
        .custom_extensions
        .push(CustomExtension::from_oid_content(RECEIPTS, value));
    let cert = sign(params);
    CertifiedKey {
        cert,
        key_pair: key,
    }
}

fn snapshot(logs: &[Log], operators: [u16; 2], fetched: u64) -> Snapshot {
    let entries: Vec<_> = logs
        .iter()
        .zip(operators)
        .map(|(log, operator)| Entry {
            spki: &log.spki,
            operator: Some(operator),
            state: State::Usable,
            expiry: None,
        })
        .collect();
    Snapshot::new(&entries, fetched, Verified::Fixture).unwrap()
}

fn parse(list: &rcgen::CertificateRevocationList) -> CertRevocationList<'_> {
    BorrowedCertRevocationList::from_der(list.der())
        .unwrap()
        .into()
}

#[test]
fn admission_needs_current_status_and_receipts_for_the_same_path() {
    let chain = Chain::new();
    let logs = [Log::new(), Log::new()];
    let issued = issue(&chain, &logs).cert;
    let leaf = EndEntityCert::try_from(issued.der()).unwrap();
    let issuers = std::slice::from_ref(chain.issuer.cert.der());
    let at = Moment::check(UNIX_EPOCH + Duration::from_secs(ISSUE)).unwrap();
    let mut identity = Identity::new("fixture.test", Trust::Public(at)).unwrap();
    identity.use_fixture_root(chain.root.cert.der());
    let (root, issuer) = (chain.root.current(), chain.issuer.current());
    let (root, issuer) = (parse(&root), parse(&issuer));
    let current = [&root, &issuer];
    let admit = |lists: &[&CertRevocationList<'_>], logs: Option<&Snapshot>| {
        identity
            .public_admission(&leaf, issuers, at, lists, logs)
            .map(|_| ())
    };

    let good = snapshot(&logs, [1, 2], ISSUE);
    assert_eq!(admit(&current, Some(&good)), Ok(()));

    // Each kind of evidence is insufficient alone. Revocation comes first,
    // so good receipts never soften a missing or positive revocation answer.
    assert_eq!(admit(&current, None), Err(Refusal::MissingTransparency));
    assert_eq!(
        admit(&[&root], Some(&good)),
        Err(Refusal::Certificate(Error::UnknownRevocationStatus))
    );
    assert_eq!(
        admit(&[], Some(&good)),
        Err(Refusal::Certificate(Error::UnknownRevocationStatus))
    );
    let revoked = chain.issuer.sign(list(LEAF));
    assert_eq!(
        admit(&[&root, &parse(&revoked)], Some(&good)),
        Err(Refusal::Certificate(Error::CertRevoked))
    );
    for (logs, reason) in [
        (snapshot(&logs, [1, 1], ISSUE), Failure::OneOperator),
        (snapshot(&logs, [1, 2], ISSUE + 1), Failure::Stale),
        (snapshot(&logs, [1, 2], ISSUE - 7 * DAY), Failure::Stale),
        (snapshot(&logs[..1], [1, 2], ISSUE), Failure::TooFewLogs),
        (fixture::VECTOR.snapshot_at(ISSUE), Failure::TooFewLogs),
    ] {
        assert_eq!(
            admit(&current, Some(&logs)),
            Err(Refusal::Transparency(reason))
        );
    }

    // The handshake has no argument for either kind of evidence. The same
    // fully evidenced leaf is refused there, before any key is released.
    let mut entries = Vec::new();
    for der in [issued.der().as_ref(), issuers[0].as_ref()] {
        entries.push(0);
        entries.extend(vector(der).unwrap());
        entries.extend([0, 0]);
    }
    let body = message(0, &entries).unwrap();
    assert_eq!(
        identity.validate(&body).err(),
        Some(crate::Error::Certificate)
    );
    let refusal = Refusal::Certificate(Error::UnknownRevocationStatus);
    assert_eq!(identity.admit(&leaf, issuers), Err(refusal));
}
