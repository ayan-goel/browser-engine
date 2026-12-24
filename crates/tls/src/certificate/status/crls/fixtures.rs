use rcgen::{
    BasicConstraints, Certificate, CertificateParams, CertificateRevocationList,
    CertificateRevocationListParams, CrlDistributionPoint, DnType, IsCa, KeyIdMethod, KeyPair,
    KeyUsagePurpose, RevokedCertParams, date_time_ymd,
};
use std::time::Duration;

// The deterministic instant lies inside the existing root review window.
// Each run uses ephemeral keys. Only the in-memory generator supplies status.
pub(in crate::certificate) const ISSUE: u64 = 1_798_761_600;
pub(in crate::certificate) const DAY: u64 = 86_400;
pub(in crate::certificate) const LEAF: u64 = 5;
pub(in crate::certificate) const INTERMEDIATE: u64 = 7;

pub(in crate::certificate) struct Authority {
    pub cert: Certificate,
    pub key: KeyPair,
}

pub(in crate::certificate) struct Chain {
    pub root: Authority,
    pub issuer: Authority,
    pub leaf: Certificate,
}

pub(in crate::certificate) fn ca(name: &str) -> CertificateParams {
    let mut params = CertificateParams::default();
    params.distinguished_name.push(DnType::CommonName, name);
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    params
}

pub(in crate::certificate) fn distribution() -> CrlDistributionPoint {
    // A URI in the certificate must never trigger automatic status retrieval.
    CrlDistributionPoint {
        uris: vec!["http://status.invalid/fixture.crl".into()],
    }
}

impl Chain {
    pub fn new() -> Self {
        let key = KeyPair::generate().unwrap();
        let root = Authority {
            cert: ca("root").self_signed(&key).unwrap(),
            key,
        };
        Self::under(root, INTERMEDIATE)
    }

    pub fn under(root: Authority, serial: u64) -> Self {
        let key = KeyPair::generate().unwrap();
        let mut params = ca("issuer");
        params.serial_number = Some(serial.into());
        params.crl_distribution_points.push(distribution());
        let issuer = Authority {
            cert: params.signed_by(&key, &root.cert, &root.key).unwrap(),
            key,
        };
        let mut params = CertificateParams::new(vec!["fixture.test".into()]).unwrap();
        params.serial_number = Some(LEAF.into());
        params.crl_distribution_points.push(distribution());
        let leaf = params
            .signed_by(&KeyPair::generate().unwrap(), &issuer.cert, &issuer.key)
            .unwrap();
        Self { root, issuer, leaf }
    }
}

pub(in crate::certificate) fn list(revoked: u64) -> CertificateRevocationListParams {
    let issue = date_time_ymd(2027, 1, 1);
    CertificateRevocationListParams {
        this_update: issue,
        next_update: issue + Duration::from_secs(2 * DAY),
        crl_number: 2_u64.into(),
        issuing_distribution_point: None,
        revoked_certs: vec![RevokedCertParams {
            serial_number: revoked.into(),
            revocation_time: date_time_ymd(2026, 12, 31),
            reason_code: None,
            invalidity_date: None,
        }],
        key_identifier_method: KeyIdMethod::Sha256,
    }
}

impl Authority {
    pub fn sign(&self, params: CertificateRevocationListParams) -> CertificateRevocationList {
        params.signed_by(&self.cert, &self.key).unwrap()
    }

    pub fn current(&self) -> CertificateRevocationList {
        self.sign(list(9))
    }
}
