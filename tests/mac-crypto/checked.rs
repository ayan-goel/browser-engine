// This module lives only in the disposable copy of the TLS tests.
use super::strict;
use rustls_pki_types::{CertificateDer, ServerName, UnixTime};
use std::time::Duration;
use webpki::{BorrowedCertRevocationList, EndEntityCert, Error, KeyUsage, ring};

const ISSUE: u64 = 1_798_761_600;
const CURRENT: &[u8] = include_bytes!("fixtures/issuer-list.der");
const ROOT_LIST: &[u8] = include_bytes!("fixtures/root-list.der");

fn check(issuer_list: &[u8], root_list: Option<&[u8]>, second: u64) -> Result<(), Error> {
    let root = CertificateDer::from_slice(include_bytes!("fixtures/root.der"));
    let issuer = CertificateDer::from_slice(include_bytes!("fixtures/issuer.der"));
    let leaf = CertificateDer::from_slice(include_bytes!("fixtures/leaf.der"));
    let cert = EndEntityCert::try_from(&leaf)?;
    let policy = super::super::reviewed().unwrap();
    let first = BorrowedCertRevocationList::from_der(issuer_list)?.into();
    let second_list = root_list
        .map(BorrowedCertRevocationList::from_der)
        .transpose()?
        .map(webpki::CertRevocationList::from);
    let mut lists = vec![&first];
    lists.extend(second_list.iter());

    // One supplied issuer must be the selected intermediate. A certificate
    // signature alone cannot substitute for webpki's full path checks.
    let anchors = [webpki::anchor_from_trusted_cert(&root)?];
    let path = cert.verify_for_usage(
        &[ring::ECDSA_P256_SHA256],
        &anchors,
        std::slice::from_ref(&issuer),
        UnixTime::since_unix_epoch(Duration::from_secs(second)),
        KeyUsage::server_auth(),
        Some(strict(&lists)?),
        Some(&|path| policy.check(path)),
    )?;
    assert_eq!(path.intermediate_certificates().count(), 1);
    cert.verify_is_valid_for_subject_name(&ServerName::try_from("fixture.test").unwrap())
}

#[test]
fn require_both_issuers_before_the_date_probe() {
    let pair = |der, second| check(der, Some(ROOT_LIST), second);
    pair(CURRENT, ISSUE).unwrap();
    assert_eq!(
        check(CURRENT, None, ISSUE),
        Err(Error::UnknownRevocationStatus)
    );
    assert_eq!(
        pair(include_bytes!("fixtures/wrong-key.der"), ISSUE),
        Err(Error::InvalidCrlSignatureForPublicKey)
    );
    assert_eq!(
        pair(include_bytes!("fixtures/revoked.der"), ISSUE),
        Err(Error::CertRevoked)
    );
    let short = include_bytes!("fixtures/short.der");
    pair(short, ISSUE + 59).unwrap();
    assert!(matches!(
        pair(short, ISSUE + 60),
        Err(Error::CrlExpired { .. })
    ));

    // These two successful verifications delimit the extra checks needed.
    // Neither a future issue nor the 24-hour age limit is enforced by webpki.
    pair(include_bytes!("fixtures/future.der"), ISSUE).unwrap();
    pair(CURRENT, ISSUE + 86_400).unwrap();
}
