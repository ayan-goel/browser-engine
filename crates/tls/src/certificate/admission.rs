use super::{
    Identity, Moment, Policy,
    transparency::{self, Evidence, Failure, Snapshot},
};
use crate::Error as TlsError;
use rustls_pki_types::{CertificateDer, SubjectPublicKeyInfoDer, UnixTime};
use std::time::{SystemTime, UNIX_EPOCH};
use webpki::{
    CertRevocationList, EndEntityCert, Error, ExpirationPolicy, KeyUsage, RevocationCheckDepth,
    RevocationOptions, RevocationOptionsBuilder, UnknownStatusPolicy, VerifiedPath,
    ring as algorithms,
};

// Use one exact set of path algorithms for certificate and browser CRL
// signatures. TLS CertificateVerify and CT have their own narrower sets.
pub(super) const PATH_ALGORITHMS: &[&dyn rustls_pki_types::SignatureVerificationAlgorithm] = &[
    algorithms::ECDSA_P256_SHA256,
    algorithms::ECDSA_P384_SHA384,
    algorithms::RSA_PSS_2048_8192_SHA256_LEGACY_KEY,
    algorithms::RSA_PSS_2048_8192_SHA384_LEGACY_KEY,
    algorithms::RSA_PKCS1_2048_8192_SHA256,
    algorithms::RSA_PKCS1_2048_8192_SHA384,
];

#[derive(Debug, PartialEq)]
pub(super) enum Refusal {
    Certificate(Error),
    Clock,
    Name,
    /// No reviewed log set was supplied.
    MissingTransparency,
    Transparency(Failure),
    /// The issuer or log data failed its checks at the point of use.
    Evidence(super::signed::Refusal),
}

impl From<Refusal> for TlsError {
    fn from(reason: Refusal) -> Self {
        match reason {
            Refusal::Name => Self::Name,
            Refusal::Clock
            | Refusal::Certificate(_)
            | Refusal::MissingTransparency
            | Refusal::Transparency(_) => Self::Certificate,
            Refusal::Evidence(_) => Self::Certificate,
        }
    }
}

/// Both strict revocation status and embedded transparency held for one path.
/// INVARIANT: Only the independent security data source may supply logs.
/// No peer data or test observation can stand in for it.
#[derive(Debug)]
pub(super) struct PublicAdmission<'a> {
    _evidence: Evidence<'a>,
}

impl Identity {
    pub(super) fn admit(
        &self,
        cert: &EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
    ) -> Result<(), Refusal> {
        match &self.policy {
            #[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
            Policy::Trial(trial) => return trial.admit(self, cert, intermediates),
            #[cfg(any(test, browser_system))]
            Policy::System(at, evaluate) => {
                let path = self.server_path(cert, intermediates, at.unix(), None)?;
                let rustls_pki_types::ServerName::DnsName(name) = &self.host else {
                    return Err(Refusal::Name);
                };
                return system_path(name.as_ref(), &path, *evaluate);
            }
            Policy::Browser(data) => return data.admit(self, cert, intermediates),
            Policy::Public(at) => {
                // No snapshot. Never substitute a list from the peer or the OS.
                self.public_admission(cert, intermediates, *at, &[], None)?;
            }
            Policy::Controlled => {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|_| Refusal::Clock)?;
                self.verify_server(cert, intermediates, UnixTime::since_unix_epoch(now), None)?;
            }
        }
        Ok(())
    }

    pub(super) fn public_admission<'a>(
        &self,
        cert: &'a EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
        at: Moment,
        lists: &[&CertRevocationList<'_>],
        logs: Option<&Snapshot>,
    ) -> Result<PublicAdmission<'a>, Refusal> {
        // INVARIANT: Judge the path and any signed lists in one webpki
        // check at the exact pre-lookup moment. Even when lists are missing,
        // preserve path and name failures before reporting missing evidence.
        let options = match strict(lists) {
            Ok(options) => options,
            Err(error) => {
                self.verify_server(cert, intermediates, at.unix(), None)?;
                return Err(Refusal::Certificate(error));
            }
        };
        let issuer = self.verify_server(cert, intermediates, at.unix(), Some(options))?;

        // webpki discards the SCT signatures, so complete signed CRLs alone
        // cannot admit a path. Check receipts last, against the issuer key of
        // the path that already passed every other rule at the same moment.
        let logs = logs.ok_or(Refusal::MissingTransparency)?;
        transparency::verify(cert, &issuer, logs, at)
            .map(|evidence| PublicAdmission {
                _evidence: evidence,
            })
            .map_err(Refusal::Transparency)
    }

    /// Returns the issuer key that signed the leaf on the selected path.
    pub(super) fn verify_server(
        &self,
        cert: &EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
        revocation: Option<RevocationOptions<'_>>,
    ) -> Result<SubjectPublicKeyInfoDer<'static>, Refusal> {
        let path = self.server_path(cert, intermediates, now, revocation)?;
        Ok(path.issuer_spki().into_owned())
    }

    fn server_path<'p>(
        &'p self,
        cert: &'p EndEntityCert<'p>,
        intermediates: &'p [CertificateDer<'p>],
        now: UnixTime,
        revocation: Option<RevocationOptions<'_>>,
    ) -> Result<VerifiedPath<'p>, Refusal> {
        let path = cert
            .verify_for_usage(
                PATH_ALGORITHMS,
                &self.roots,
                intermediates,
                now,
                KeyUsage::server_auth(),
                revocation,
                Some(&|path| self.veto(path)),
            )
            .map_err(Refusal::Certificate)?;
        cert.verify_is_valid_for_subject_name(&self.host)
            .map_err(|_| Refusal::Name)?;
        Ok(path)
    }

    /// Each rule here may only refuse a path that webpki already built.
    fn veto(&self, path: &VerifiedPath<'_>) -> Result<(), Error> {
        #[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
        if let Policy::Trial(trial) = &self.policy {
            trial.covers(path)?;
        }
        if let Policy::Browser(browser) = &self.policy {
            browser.covers(path)?;
        }
        self.status.check(path)
    }
}

pub(super) fn strict<'a>(
    lists: &'a [&'a CertRevocationList<'a>],
) -> Result<RevocationOptions<'a>, Error> {
    // webpki ignores expiry by default. A missing list or uncovered
    // non-anchor must also prevent admission.
    Ok(RevocationOptionsBuilder::new(lists)
        .map_err(|_| Error::UnknownRevocationStatus)?
        .with_depth(RevocationCheckDepth::Chain)
        .with_status_policy(UnknownStatusPolicy::Deny)
        .with_expiration_policy(ExpirationPolicy::Enforce)
        .build())
}

#[cfg(any(test, browser_system))]
fn system_path(
    name: &str,
    path: &VerifiedPath<'_>,
    evaluate: super::SystemCheck,
) -> Result<(), Refusal> {
    // INVARIANT: Extra peer certificates never select an OS trust root.
    // Send only the leaf and the intermediates that webpki actually used.
    let chain: Vec<_> = std::iter::once(path.end_entity().der())
        .chain(path.intermediate_certificates().map(|cert| cert.der()))
        .collect();
    let bytes: Vec<&[u8]> = chain.iter().map(AsRef::as_ref).collect();
    let denied = || Refusal::Certificate(Error::UnknownIssuer);
    let root = CertificateDer::from(evaluate(name, &bytes).ok_or_else(denied)?);
    let chosen = webpki::anchor_from_trusted_cert(&root).map_err(Refusal::Certificate)?;
    // Both validators enforce their own constraints. A different key or
    // subject, even in a locally trusted root, cannot authorize this path.
    let expected = path.anchor();
    if chosen.subject != expected.subject
        || chosen.subject_public_key_info != expected.subject_public_key_info
    {
        return Err(denied());
    }
    Ok(())
}
