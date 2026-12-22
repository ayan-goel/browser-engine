use crate::certificate::{Identity, Trust};
use rustls_pki_types::{CertificateDer, TrustAnchor, UnixTime};
use std::time::Duration;
use webpki::{EndEntityCert, Error, KeyUsage, ring};

// Both public leaves have expired. Pin the upstream verification instants
// and leaf boundaries here so the handshake keeps its real clock.
struct Chain {
    host: &'static str,
    leaf: &'static [u8],
    intermediates: &'static [CertificateDer<'static>],
    at: u64,
    not_before: u64,
    not_after: u64,
}

const TUBITAK: Chain = Chain {
    host: "testssl.kamusm.gov.tr",
    leaf: include_bytes!("../../../tests/chains/tubitak/subj.der"),
    intermediates: &[CertificateDer::from_slice(include_bytes!(
        "../../../tests/chains/tubitak/inter.der"
    ))],
    at: 1_493_668_479,
    not_before: 1_488_865_447,
    not_after: 1_583_473_447,
};

const AMAZON: Chain = Chain {
    host: "valid.rootca3.demo.amazontrust.com",
    leaf: include_bytes!("../../../tests/chains/amazon/valid.rootca3.demo.amazontrust.com.cer"),
    intermediates: &[CertificateDer::from_slice(include_bytes!(
        "../../../tests/chains/amazon/e2m03.cer"
    ))],
    at: 1_740_304_936,
    not_before: 1_740_182_400,
    not_after: 1_746_057_599,
};

fn time(seconds: u64) -> UnixTime {
    UnixTime::since_unix_epoch(Duration::from_secs(seconds))
}

impl Chain {
    fn identity(&self) -> Identity {
        Identity::new(self.host, Trust::Mozilla).unwrap()
    }

    fn verify(&self, identity: &Identity, at: u64) -> Result<TrustAnchor<'static>, Error> {
        // Only the two path algorithms used by these vectors are needed.
        // Neither fixture supplies a root or a fallback trust source.
        let leaf = CertificateDer::from(self.leaf);
        let cert = EndEntityCert::try_from(&leaf)?;
        let path = cert.verify_for_usage(
            &[ring::RSA_PKCS1_2048_8192_SHA256, ring::ECDSA_P256_SHA256],
            &identity.roots,
            self.intermediates,
            time(at),
            KeyUsage::server_auth(),
            None,
            Some(&|path| identity.status.check(path)),
        )?;
        cert.verify_is_valid_for_subject_name(&identity.host)?;
        Ok(path.anchor().to_owned())
    }
}

#[test]
fn retained_server_paths_require_the_intermediate_and_selected_anchor() {
    for chain in [TUBITAK, AMAZON] {
        let mut identity = chain.identity();
        let anchor = chain.verify(&identity, chain.at).unwrap();
        assert!(identity.roots.contains(&anchor));
        let incomplete = Chain {
            intermediates: &[],
            ..chain
        };
        assert_eq!(
            incomplete.verify(&identity, chain.at),
            Err(Error::UnknownIssuer)
        );

        // Remove the actual issuer from a private copy to rule out alternate
        // paths for these exact inputs without touching the shared snapshot.
        identity.roots.to_mut().retain(|root| *root != anchor);
        assert_eq!(chain.verify(&identity, chain.at), Err(Error::UnknownIssuer));
    }
}

#[test]
fn an_intermediate_cannot_serve_as_the_server_leaf() {
    for chain in [TUBITAK, AMAZON] {
        let ca = Chain {
            leaf: chain.intermediates[0].as_ref(),
            intermediates: &[],
            ..chain
        };
        assert_eq!(
            ca.verify(&ca.identity(), ca.at),
            Err(Error::CaUsedAsEndEntity)
        );
    }
}

#[test]
fn a_permitted_subtree_does_not_authorize_another_hostname() {
    let other = Identity::new("other.kamusm.gov.tr", Trust::Mozilla).unwrap();
    assert!(matches!(
        TUBITAK.verify(&other, TUBITAK.at),
        Err(Error::CertNotValidForName(_))
    ));
}

#[test]
fn retained_dns_constraint_permits_only_the_tr_subtree() {
    let tubitak = TUBITAK.verify(&TUBITAK.identity(), TUBITAK.at).unwrap();
    assert_eq!(
        tubitak.name_constraints.as_deref(),
        Some(b"\xa0\x070\x05\x82\x03.tr".as_slice())
    );
    let mut amazon = AMAZON.identity();
    let issuer = AMAZON.verify(&amazon, AMAZON.at).unwrap();
    assert!(issuer.name_constraints.is_none());

    // The Amazon leaf already passed hostname and path checks. Tighten only
    // its issuer in a test-local copy so the DNS constraint isolates failure.
    let selected = amazon
        .roots
        .to_mut()
        .iter_mut()
        .find(|root| **root == issuer)
        .unwrap();
    selected.name_constraints = tubitak.name_constraints;
    assert_eq!(
        AMAZON.verify(&amazon, AMAZON.at),
        Err(Error::NameConstraintViolation)
    );
}

#[test]
fn leaf_validity_includes_both_endpoints_and_no_adjacent_second() {
    for chain in [TUBITAK, AMAZON] {
        let identity = chain.identity();
        chain.verify(&identity, chain.not_before).unwrap();
        chain.verify(&identity, chain.not_after).unwrap();
        assert_eq!(
            chain.verify(&identity, chain.not_before - 1),
            Err(Error::CertNotValidYet {
                time: time(chain.not_before - 1),
                not_before: time(chain.not_before),
            })
        );
        assert_eq!(
            chain.verify(&identity, chain.not_after + 1),
            Err(Error::CertExpired {
                time: time(chain.not_after + 1),
                not_after: time(chain.not_after),
            })
        );
    }
}

#[test]
fn retained_paths_do_not_establish_certificate_transparency() {
    // Both paths verify at their historical instants. The SCT accessor
    // reports unauthenticated metadata even when the certificate is valid.
    for (chain, expected_logs) in [(TUBITAK, 0), (AMAZON, 3)] {
        chain.verify(&chain.identity(), chain.at).unwrap();
        let leaf = CertificateDer::from(chain.leaf);
        let cert = EndEntityCert::try_from(&leaf).unwrap();
        let logs: std::collections::BTreeSet<_> = cert
            .sct_log_timestamps()
            .unwrap()
            .map(|entry| entry.unwrap().log_id)
            .collect();
        assert_eq!(logs.len(), expected_logs);
    }
}
