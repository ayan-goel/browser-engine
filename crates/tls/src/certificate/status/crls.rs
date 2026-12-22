//! Test the pinned verifier's offline CRL capabilities without installing
//! synthetic revocation material in the handshake.
use rcgen::{
    BasicConstraints, CertificateParams, CertificateRevocationListParams, DnType, IsCa,
    KeyIdMethod, KeyPair, RevokedCertParams, date_time_ymd,
};
use rustls_pki_types::UnixTime;
use std::time::Duration;
use webpki::{
    BorrowedCertRevocationList, CertRevocationList, EndEntityCert, Error, ExpirationPolicy,
    KeyUsage, RevocationCheckDepth, RevocationOptions, RevocationOptionsBuilder,
    UnknownStatusPolicy, ring,
};

fn strict<'a>(lists: &'a [&'a CertRevocationList<'a>]) -> Result<RevocationOptions<'a>, Error> {
    // Verification defaults to ignoring expiry. Never fall back to a
    // certificate-only check when the caller supplied no status.
    Ok(RevocationOptionsBuilder::new(lists)
        .map_err(|_| Error::UnknownRevocationStatus)?
        .with_depth(RevocationCheckDepth::Chain)
        .with_status_policy(UnknownStatusPolicy::Deny)
        .with_expiration_policy(ExpirationPolicy::Enforce)
        .build())
}

#[test]
fn strict_crls_require_coverage_authenticity_and_unexpired_status() {
    let key = KeyPair::generate().unwrap();
    let mut ca = CertificateParams::default();
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca.distinguished_name.push(DnType::CommonName, "issuer");
    let root = ca.clone().self_signed(&key).unwrap();
    let anchor = webpki::anchor_from_trusted_cert(root.der()).unwrap();
    let mut params = CertificateParams::new(vec!["fixture.test".into()]).unwrap();
    params.serial_number = Some(5_u64.into());
    let leaf = params
        .signed_by(&KeyPair::generate().unwrap(), &root, &key)
        .unwrap();
    let cert = EndEntityCert::try_from(leaf.der()).unwrap();

    // The fixed dates isolate CRL expiry from the much longer certificate
    // lifetime. Never defer to the machine clock or a responder.
    let issue = |name: &str, key: &KeyPair, serial: u64| {
        let mut issuer = ca.clone();
        issuer.distinguished_name.push(DnType::CommonName, name);
        let issuer = issuer.self_signed(key).unwrap();
        CertificateRevocationListParams {
            this_update: date_time_ymd(2027, 1, 1),
            next_update: date_time_ymd(2027, 1, 2),
            crl_number: 1_u64.into(),
            issuing_distribution_point: None,
            revoked_certs: vec![RevokedCertParams {
                serial_number: serial.into(),
                revocation_time: date_time_ymd(2026, 12, 31),
                reason_code: None,
                invalidity_date: None,
            }],
            key_identifier_method: KeyIdMethod::Sha256,
        }
        .signed_by(&issuer, key)
        .unwrap()
    };
    let verify = |der: &[u8], seconds| {
        let crl = BorrowedCertRevocationList::from_der(der).unwrap().into();
        let lists = [&crl];
        cert.verify_for_usage(
            &[ring::ECDSA_P256_SHA256],
            std::slice::from_ref(&anchor),
            &[],
            UnixTime::since_unix_epoch(Duration::from_secs(seconds)),
            KeyUsage::server_auth(),
            Some(strict(&lists)?),
            Some(&|path| super::reviewed().unwrap().check(path)),
        )
        .map(|_| ())
    };
    let expiry = 1_798_848_000;
    let good = issue("issuer", &key, 6);
    verify(good.der(), expiry - 1).unwrap();
    for at in [expiry, expiry + 1] {
        assert!(matches!(
            verify(good.der(), at),
            Err(Error::CrlExpired { .. })
        ));
    }
    let revoked = issue("issuer", &key, 5);
    assert_eq!(verify(revoked.der(), expiry - 1), Err(Error::CertRevoked));
    let unknown = issue("different", &key, 6);
    assert_eq!(
        verify(unknown.der(), expiry - 1),
        Err(Error::UnknownRevocationStatus)
    );
    let wrong = issue("issuer", &KeyPair::generate().unwrap(), 6);
    assert_eq!(
        verify(wrong.der(), expiry - 1),
        Err(Error::InvalidCrlSignatureForPublicKey)
    );
}

mod fixtures;
mod issuer;
