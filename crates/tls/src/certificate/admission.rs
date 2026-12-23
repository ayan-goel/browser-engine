use super::{Identity, Moment};
use crate::Error as TlsError;
use rustls_pki_types::{CertificateDer, UnixTime};
use std::time::{SystemTime, UNIX_EPOCH};
use webpki::{
    CertRevocationList, EndEntityCert, Error, ExpirationPolicy, KeyUsage, RevocationCheckDepth,
    RevocationOptions, RevocationOptionsBuilder, UnknownStatusPolicy, ring as algorithms,
};

#[derive(Debug, PartialEq)]
pub(super) enum Refusal {
    Certificate(Error),
    Clock,
    Name,
    MissingTransparency,
}

impl From<Refusal> for TlsError {
    fn from(reason: Refusal) -> Self {
        match reason {
            Refusal::Name => Self::Name,
            Refusal::Clock | Refusal::Certificate(_) | Refusal::MissingTransparency => {
                Self::Certificate
            }
        }
    }
}

// No approved verifier binds fresh status and embedded SCTs to a path.
// INVARIANT: No peer data or test observation can construct this proof.
#[derive(Debug)]
pub(super) enum PublicAdmission {}

impl Identity {
    pub(super) fn admit(
        &self,
        cert: &EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
    ) -> Result<(), Refusal> {
        if let Some(at) = self.public_at {
            // No authenticated issuer corpus ships. Never substitute a
            // list from Certificate, the OS or the synthetic review.
            self.public_admission(cert, intermediates, at, &[])?;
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
        self.verify_server(cert, intermediates, at.unix(), Some(options))?;

        // webpki discards the SCT signatures. Even complete signed CRLs
        // cannot establish transparency for the selected leaf and issuer.
        Err(Refusal::MissingTransparency)
    }

    pub(super) fn verify_server(
        &self,
        cert: &EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
        revocation: Option<RevocationOptions<'_>>,
    ) -> Result<(), Refusal> {
        cert.verify_for_usage(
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
            Some(&|path| self.status.check(path)),
        )
        .map_err(Refusal::Certificate)?;
        cert.verify_is_valid_for_subject_name(&self.host)
            .map_err(|_| Refusal::Name)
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
