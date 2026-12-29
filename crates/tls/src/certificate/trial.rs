//! Evidence for one approved page, compiled in and never refreshed (ADR 240).
//!
//! Exists only in unit tests and in a build with both the feature and the
//! compiler flag. It can refuse a path that webpki accepted, never the reverse.

use super::{
    Identity, Moment, admission,
    signed::{Clock, Refusal, crl, scope},
};
use crate::{Error, Result};
use ring::digest::{SHA256, digest};
use rustls_pki_types::CertificateDer;
use std::sync::Arc;
use std::time::SystemTime;
#[cfg(test)]
use std::time::UNIX_EPOCH;
use webpki::{EndEntityCert, VerifiedPath};

mod evidence;
mod material;
#[cfg(test)]
pub(super) mod tests;

use evidence::Evidence;
use material::Material;

/// Proof that the whole bundle passed. INVARIANT: Only `Evidence::read`
/// makes one, so no other code can mark a log set as verified.
#[derive(Clone, Copy, Debug)]
pub(super) struct Checked(());

/// The compiled bundle and the latest clock reading. Clones share the
/// reading, so one hop cannot forget what another one saw.
#[derive(Clone)]
pub struct Trial(Arc<Bundle>);

struct Bundle {
    material: Material,
    clock: Clock,
}

impl Trial {
    /// Takes no evidence as an argument. The bundle is compiled in, and this
    /// fails when none was reviewed or when any check on it fails.
    pub fn open(clock: fn() -> SystemTime) -> Result<Self> {
        let material = material::REVIEWED.ok_or(Error::Certificate)?;
        // A digest typed for the wrong issuer must stop the build's one use,
        // not load a page under a list nobody approved.
        if !material.approved() {
            return Err(Error::Certificate);
        }
        let trial = Self::with(material, clock);
        let evidence = trial.examine().map_err(map_refusal)?;
        // Only this immutable bundle can reach a real handshake. No
        // other pinned issuer or page inherits M01's scope exception.
        if evidence.status[1]
            .list
            .issuing_distribution_point()
            .is_some()
            && !material.approved_scope()
        {
            return Err(Error::Certificate);
        }
        Ok(trial)
    }

    fn with(material: Material, clock: fn() -> SystemTime) -> Self {
        Self(Arc::new(Bundle {
            material,
            clock: Clock::new(clock),
        }))
    }

    pub fn host(&self) -> &'static str {
        self.0.material.host
    }

    pub fn path(&self) -> &'static str {
        self.0.material.path
    }

    /// Repeat every check now. Call this before each lookup, because stale
    /// evidence must not even cause a DNS question.
    pub fn check(&self) -> Result<()> {
        self.examine().map(|_| ()).map_err(map_refusal)
    }

    /// Nothing is cached between calls, so no earlier answer can be reused
    /// after the evidence behind it expired.
    fn examine(&self) -> std::result::Result<Evidence, Refusal> {
        Evidence::read(&self.0.material, self.now()?)
    }

    fn now(&self) -> std::result::Result<Moment, Refusal> {
        self.0.clock.now()
    }

    /// Judge one certificate with evidence that is checked again here, not
    /// with the answer from before the lookup.
    pub(super) fn admit(
        &self,
        identity: &Identity,
        cert: &EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
    ) -> std::result::Result<(), admission::Refusal> {
        let evidence = self.examine()?;
        let [root, authority] = &evidence.status;
        let lists = [&root.list, &authority.list];
        identity.public_admission(
            cert,
            intermediates,
            evidence.at,
            &lists,
            Some(&evidence.logs),
        )?;
        // webpki can apply a named list on issuer alone if the leaf
        // lacks a point. Require an explicit exact match on this leaf.
        if authority.list.issuing_distribution_point().is_some() {
            scope::covers(cert.der().as_ref(), scope::M01).ok_or(Refusal::Scope)?;
        }
        evidence.fresh(self.now()?)?;
        Ok(())
    }

    /// INVARIANT: The path is the leaf, the reviewed authority and the
    /// reviewed root, with nothing between or beside them. Another path to
    /// a trusted root has no reviewed status, even if a list seems to apply.
    pub(super) fn covers(&self, path: &VerifiedPath<'_>) -> std::result::Result<(), webpki::Error> {
        let refused = webpki::Error::UnknownRevocationStatus;
        let [root, authority] = &self.0.material.issuers;
        let mut between = path.intermediate_certificates();
        let (Some(issuer), None) = (between.next(), between.next()) else {
            return Err(refused);
        };
        let root = CertificateDer::from(root.certificate);
        let root = webpki::anchor_from_trusted_cert(&root)?;
        let anchor = path.anchor();
        if digest(&SHA256, issuer.der().as_ref()).as_ref() != authority.certificate_sha256
            || anchor.subject != root.subject
            || anchor.subject_public_key_info != root.subject_public_key_info
        {
            return Err(refused);
        }
        Ok(())
    }
}

fn map_refusal(reason: Refusal) -> Error {
    match reason {
        Refusal::Clock | Refusal::Regressed => Error::Clock,
        _ => Error::Certificate,
    }
}
