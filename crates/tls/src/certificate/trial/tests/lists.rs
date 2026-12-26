//! Issuer signatures, numbers, scope and structure of the two CRLs.
use super::*;
use rcgen::{CertificateRevocationList, CrlIssuingDistributionPoint, KeyPair};
use webpki::Error as Path;

/// Replaces the second issuer's list and keeps its digest correct.
fn with(approved: &Approved, list: &[u8]) -> std::result::Result<(), admission::Refusal> {
    let certificate = approved.chain.issuer.cert.der();
    approved.after(|material| material.issuers[1] = issuer(certificate, list))
}

fn signed(
    approved: &Approved,
    change: impl FnOnce(&mut rcgen::CertificateRevocationListParams),
) -> CertificateRevocationList {
    let mut params = revoking(9);
    change(&mut params);
    approved.chain.issuer.sign(params)
}

#[test]
fn a_number_below_the_last_one_is_refused() {
    let approved = Approved::new();
    for index in 0..2 {
        let floor =
            |number: [u8; 20]| approved.after(|material| material.issuers[index].floor = number);
        assert_eq!(floor(numbered(1)), Ok(()));
        assert_eq!(floor(numbered(3)), evidence(Refusal::Number));
        let mut large = [0; 20];
        large[0] = 1;
        assert_eq!(floor(large), evidence(Refusal::Number));
    }
    // A number of the full permitted length still compares by value.
    let long = signed(&approved, |params| {
        params.crl_number = rcgen::SerialNumber::from_slice(&[0x7f; 20]);
    });
    assert_eq!(with(&approved, long.der()), Ok(()));
}

#[test]
fn only_the_reviewed_issuer_can_sign_its_list() {
    let approved = Approved::new();
    let root = approved.chain.root.current();
    assert_eq!(with(&approved, root.der()), evidence(Refusal::Signature));
    let stranger = Chain::new().issuer.current();
    assert_eq!(
        with(&approved, stranger.der()),
        evidence(Refusal::Signature)
    );

    // The right key under another name does not speak for this issuer.
    let key = &approved.chain.issuer.key;
    let renamed = crate::certificate::status::crls::fixtures::ca("renamed")
        .self_signed(key)
        .unwrap();
    let renamed = revoking(9).signed_by(&renamed, key).unwrap();
    assert_eq!(with(&approved, renamed.der()), evidence(Refusal::Scope));
}

#[test]
fn one_issuer_cannot_fill_both_places() {
    let approved = Approved::new();
    for index in 0..2 {
        let result = approved.after(|material| {
            material.issuers = [material.issuers[index]; 2];
        });
        assert_eq!(result, evidence(Refusal::Scope));
    }
}

#[test]
fn a_revoked_leaf_or_authority_is_refused() {
    let approved = Approved::new();
    let Chain {
        root,
        issuer: authority,
        ..
    } = &approved.chain;
    for (index, signer, serial) in [(0, root, INTERMEDIATE), (1, authority, LEAF)] {
        let list = signer.sign(revoking(serial));
        let result = approved.after(|material| {
            material.issuers[index] = issuer(signer.cert.der(), list.der());
        });
        assert_eq!(
            result,
            Err(admission::Refusal::Certificate(Path::CertRevoked))
        );
    }
}

#[test]
fn a_partial_list_is_refused_even_when_it_is_signed() {
    let approved = Approved::new();
    let partial = signed(&approved, |params| {
        params.issuing_distribution_point = Some(CrlIssuingDistributionPoint {
            distribution_point: crate::certificate::status::crls::fixtures::distribution(),
            scope: None,
        });
    });
    assert_eq!(with(&approved, partial.der()), evidence(Refusal::Status));
}

#[test]
fn a_future_list_is_refused() {
    let approved = Approved::new();
    let future = signed(&approved, |params| {
        params.this_update += Duration::from_secs(1);
    });
    assert_eq!(with(&approved, future.der()), evidence(Refusal::Issued));
}

#[test]
fn an_unsupported_signature_algorithm_is_refused() {
    let approved = Approved::new();
    let key = KeyPair::generate_for(&rcgen::PKCS_ECDSA_P384_SHA384).unwrap();
    let list = revoking(9)
        .signed_by(&approved.chain.issuer.cert, &key)
        .unwrap();
    assert_eq!(with(&approved, list.der()), evidence(Refusal::Status));
}

#[test]
fn no_changed_truncated_or_extended_list_is_accepted() {
    let approved = Approved::new();
    let good = approved.chain.issuer.current().der().to_vec();
    let der = approved.chain.issuer.cert.der().clone();
    let certificate = EndEntityCert::try_from(&der).unwrap();
    let read = |list: &[u8]| super::super::crl::read(list, &certificate).map(|_| ());
    assert_eq!(read(&good), Ok(()));
    for index in 0..good.len() {
        assert!(read(&good[..index]).is_err());
        for bit in [0x01, 0x80] {
            let mut changed = good.clone();
            changed[index] ^= bit;
            assert!(read(&changed).is_err(), "{index}");
        }
    }
    assert_eq!(read(&[&good[..], &[0]].concat()), Err(Refusal::Status));
    assert_eq!(read(&vec![0x30; 4 * 1024 * 1024 + 1]), Err(Refusal::Status));
}

#[test]
fn a_list_longer_than_two_length_octets_is_read_whole() {
    let approved = Approved::new();
    let mut params = revoking(9);
    let revocation_time = params.revoked_certs[0].revocation_time;
    // The leaf's serial comes last, behind more than 64 KiB of others.
    params.revoked_certs = (10_000..14_000u64)
        .chain([LEAF])
        .map(|serial| rcgen::RevokedCertParams {
            serial_number: serial.into(),
            revocation_time,
            reason_code: None,
            invalidity_date: None,
        })
        .collect();
    let long = approved.chain.issuer.sign(params);
    assert!(long.der().len() > 65_535);
    let refusal = admission::Refusal::Certificate(Path::CertRevoked);
    assert_eq!(with(&approved, long.der()), Err(refusal));
}

#[test]
fn an_entry_with_a_reason_still_revokes_and_others_do_not_matter() {
    use rcgen::RevocationReason::*;
    let approved = Approved::new();
    let result = |serial: u64, reason| {
        let list = signed(&approved, |params| {
            params.revoked_certs[0].serial_number = serial.into();
            params.revoked_certs[0].reason_code = Some(reason);
        });
        with(&approved, list.der())
    };
    let revoked = Err(admission::Refusal::Certificate(Path::CertRevoked));
    for reason in [
        KeyCompromise,
        AffiliationChanged,
        Superseded,
        CessationOfOperation,
        PrivilegeWithdrawn,
    ] {
        assert_eq!(result(LEAF, reason), revoked);
        assert_eq!(result(9, reason), Ok(()));
    }
}
