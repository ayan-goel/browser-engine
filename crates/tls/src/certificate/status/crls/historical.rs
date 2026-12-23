//! The retained public paths have certificate bytes but no issuer-signed lists.
use super::{fixtures, strict};
use crate::certificate::{Identity, Moment, Trust, admission::Refusal};
use rcgen::{CertificateParams, DistinguishedName, DnType, DnValue, KeyPair, date_time_ymd};
use rustls_pki_types::{CertificateDer, UnixTime};
use std::time::{Duration, UNIX_EPOCH};
use webpki::{BorrowedCertRevocationList, EndEntityCert, Error};

struct HistoricalPath {
    host: &'static str,
    leaf: &'static [u8],
    intermediate: &'static [u8],
    at: u64,
    expiry: u64,
}

// Use the same inputs and upstream instants as the retained root controls.
// No historical time may enter the handshake through a public Moment.
const AMAZON: HistoricalPath = HistoricalPath {
    host: "valid.rootca3.demo.amazontrust.com",
    leaf: include_bytes!("../../../../tests/chains/amazon/valid.rootca3.demo.amazontrust.com.cer"),
    intermediate: include_bytes!("../../../../tests/chains/amazon/e2m03.cer"),
    at: 1_740_304_936,
    expiry: 1_746_057_599,
};

const TUBITAK: HistoricalPath = HistoricalPath {
    host: "testssl.kamusm.gov.tr",
    leaf: include_bytes!("../../../../tests/chains/tubitak/subj.der"),
    intermediate: include_bytes!("../../../../tests/chains/tubitak/inter.der"),
    at: 1_493_668_479,
    expiry: 1_583_473_447,
};

fn wrong_signer() -> rcgen::CertificateRevocationList {
    // Match the name in webpki-roots 1.0.12, but sign with an ephemeral
    // test key. This must fail authentication even at a valid list date.
    let mut name = DistinguishedName::new();
    for (kind, value) in [
        (DnType::CountryName, "US"),
        (DnType::OrganizationName, "Amazon"),
        (DnType::CommonName, "Amazon Root CA 3"),
    ] {
        name.push(kind, DnValue::PrintableString(value.try_into().unwrap()));
    }
    let mut params = CertificateParams::default();
    params.distinguished_name = name;
    let key = KeyPair::generate().unwrap();
    let signer = params.self_signed(&key).unwrap();
    let mut list = fixtures::list(9);
    list.revoked_certs.clear();
    list.this_update = date_time_ymd(2025, 2, 23);
    list.next_update = date_time_ymd(2025, 2, 24);
    list.signed_by(&signer, &key).unwrap()
}

#[test]
fn retained_paths_have_no_authenticated_status_or_public_time_overlap() {
    let list = wrong_signer();
    let parsed = BorrowedCertRevocationList::from_der(list.der())
        .unwrap()
        .into();
    let lists = [&parsed];
    let start = UNIX_EPOCH + Duration::from_secs(1_797_915_540);
    assert_eq!(
        Moment::check(start - Duration::from_secs(1)).unwrap_err(),
        crate::Error::Clock
    );
    let first = Moment::check(start).unwrap();

    for (path, reason) in [
        (AMAZON, Error::InvalidCrlSignatureForPublicKey),
        (TUBITAK, Error::UnknownRevocationStatus),
    ] {
        let identity = Identity::new(path.host, Trust::Public(first)).unwrap();
        let der = CertificateDer::from(path.leaf);
        let leaf = EndEntityCert::try_from(&der).unwrap();
        let chain = [CertificateDer::from(path.intermediate)];
        let elapsed = Duration::from_secs(path.at);
        let then = UnixTime::since_unix_epoch(elapsed);
        identity.verify_server(&leaf, &chain, then, None).unwrap();
        assert_eq!(
            identity.verify_server(&leaf, &chain, then, Some(strict(&lists).unwrap())),
            Err(Refusal::Certificate(reason))
        );

        // Use production admission with the unchanged empty issuer source.
        // Expiry at the first permitted second rules out the whole window.
        assert_eq!(
            Moment::check(UNIX_EPOCH + elapsed).unwrap_err(),
            crate::Error::Clock
        );
        assert_eq!(
            identity.admit(&leaf, &chain),
            Err(Refusal::Certificate(Error::CertExpired {
                time: first.unix(),
                not_after: UnixTime::since_unix_epoch(Duration::from_secs(path.expiry)),
            }))
        );
    }
}
