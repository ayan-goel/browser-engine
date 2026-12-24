use super::{
    Identity, Moment,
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

#[derive(Debug, PartialEq)]
pub(super) enum Refusal {
    Certificate(Error),
    Clock,
    Name,
    /// No reviewed log set was supplied. Ordinary builds always stop here.
    MissingTransparency,
    Transparency(Failure),
    /// The compiled bundle failed its own checks at the point of use.
    #[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
    Evidence(super::trial::Refusal),
}

impl From<Refusal> for TlsError {
    fn from(reason: Refusal) -> Self {
        match reason {
            Refusal::Name => Self::Name,
            Refusal::Clock
            | Refusal::Certificate(_)
            | Refusal::MissingTransparency
            | Refusal::Transparency(_) => Self::Certificate,
            #[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
            Refusal::Evidence(_) => Self::Certificate,
        }
    }
}

/// Both strict revocation status and embedded transparency held for one path.
/// INVARIANT: The evidence needs a reviewed log set, which has no constructor
/// in an ordinary build. No peer data or test observation can stand in for it.
#[derive(Debug)]
#[cfg_attr(test, expect(dead_code, reason = "Holding the evidence is the proof."))]
pub(super) struct PublicAdmission(Evidence);

impl Identity {
    pub(super) fn admit(
        &self,
        cert: &EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
    ) -> Result<(), Refusal> {
        #[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
        if let Some(trial) = &self.trial {
            return trial.admit(self, cert, intermediates);
        }
        if let Some(at) = self.public_at {
            // No authenticated issuer corpus or log set ships. Never substitute
            // a list from Certificate, the OS or the synthetic review.
            self.public_admission(cert, intermediates, at, &[], None)?;
        } else {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| Refusal::Clock)?;
            self.verify_server(cert, intermediates, UnixTime::since_unix_epoch(now), None)?;
        }
        Ok(())
    }

    pub(super) fn public_admission(
        &self,
        cert: &EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
        at: Moment,
        lists: &[&CertRevocationList<'_>],
        logs: Option<&Snapshot>,
    ) -> Result<PublicAdmission, Refusal> {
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
        transparency::verify(cert.der().as_ref(), &issuer, logs, at)
            .map(PublicAdmission)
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
        let path = cert
            .verify_for_usage(
                &[
                    algorithms::ECDSA_P256_SHA256,
                    algorithms::ECDSA_P384_SHA384,
                    algorithms::RSA_PSS_2048_8192_SHA256_LEGACY_KEY,
                    algorithms::RSA_PSS_2048_8192_SHA384_LEGACY_KEY,
                    algorithms::RSA_PKCS1_2048_8192_SHA256,
                    algorithms::RSA_PKCS1_2048_8192_SHA384,
                ],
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
        Ok(path.issuer_spki().into_owned())
    }

    /// Each rule here may only refuse a path that webpki already built.
    fn veto(&self, path: &VerifiedPath<'_>) -> Result<(), Error> {
        #[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
        if let Some(trial) = &self.trial {
            trial.covers(path)?;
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
