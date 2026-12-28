//! The update channel can only narrow the compiled root set.
use super::{Identity, Trust, roots};
use crate::{Error, Result};
use rustls_pki_types::{CertificateDer, TrustAnchor, pem::PemObject};
use std::borrow::Cow;

impl Identity {
    pub(crate) fn publisher(name: &str, pem: &[u8]) -> Result<Self> {
        if pem.len() > 4 << 20 {
            return Err(Error::Limit);
        }
        let mut system = Vec::new();
        for der in CertificateDer::pem_slice_iter(pem) {
            if system.len() == 512 {
                return Err(Error::Limit);
            }
            let der = der.map_err(|_| Error::Certificate)?;
            let anchor = webpki::anchor_from_trusted_cert(&der).map_err(|_| Error::Certificate)?;
            system.push(anchor.to_owned());
        }
        let mut identity = Identity::new(name, Trust::Mozilla)?;
        identity.roots = Cow::Owned(shared(&system)?);
        Ok(identity)
    }
}

fn shared(system: &[TrustAnchor<'_>]) -> Result<Vec<TrustAnchor<'static>>> {
    // Take the reviewed copy so any name constraints it carries survive.
    // A different system restriction cannot be discarded either.
    let anchors: Vec<_> = roots::mozilla()?
        .iter()
        .filter(|root| {
            system.iter().any(|anchor| {
                root.subject == anchor.subject
                    && root.subject_public_key_info == anchor.subject_public_key_info
                    && (anchor.name_constraints.is_none()
                        || anchor.name_constraints == root.name_constraints)
            })
        })
        .cloned()
        .collect();
    if anchors.is_empty() {
        return Err(Error::Certificate);
    }
    Ok(anchors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neither_local_additions_nor_excluded_roots_can_expand_publisher_trust() {
        let local = rcgen::generate_simple_self_signed(vec!["fixture.test".into()]).unwrap();
        let der = local.cert.der();
        let anchor = webpki::anchor_from_trusted_cert(der).unwrap();
        assert!(shared(&[anchor]).is_err());
        let reviewed = roots::mozilla().unwrap();
        assert_eq!(shared(&reviewed[..1]).unwrap(), &reviewed[..1]);
        assert!(Identity::publisher("valid.apple.com", b"").is_err());
        assert!(
            Identity::publisher(
                "valid.apple.com",
                include_bytes!("../../tests/dated-roots.pem")
            )
            .is_err()
        );
    }
}
