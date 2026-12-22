use crate::{Error, Result, wire::Reader};
use ring::digest;
use rustls_pki_types::{CertificateDer, DnsName, ServerName, TrustAnchor, UnixTime};
use std::borrow::Cow;
use std::time::{SystemTime, UNIX_EPOCH};
use webpki::{EndEntityCert, KeyUsage, ring as algorithms};

mod clock;
mod roots;
mod status;

pub use clock::Moment;

const P256_SHA256: u16 = 0x0403;
const P384_SHA384: u16 = 0x0503;
const PSS_RSAE_SHA256: u16 = 0x0804;
const PSS_RSAE_SHA384: u16 = 0x0805;

// The same extension covers certificate paths. Its final two PKCS#1
// entries must never be accepted for TLS 1.3 CertificateVerify (§4.2.3).
pub const SCHEMES: [u16; 6] = [
    P256_SHA256,
    P384_SHA384,
    PSS_RSAE_SHA256,
    PSS_RSAE_SHA384,
    0x0401,
    0x0501,
];

/// Select exactly one trust source before any peer bytes arrive.
pub enum Trust<'a> {
    Explicit(&'a [u8]),
    Mozilla,
    /// The same reviewed roots, judged only at an already checked moment.
    Public(Moment),
}

pub struct Identity {
    host: ServerName<'static>,
    roots: Cow<'static, [TrustAnchor<'static>]>,
    at: Option<Moment>,
    status: status::Policy<'static>,
}

impl Identity {
    pub fn new(name: &str, trust: Trust<'_>) -> Result<Self> {
        let dns = DnsName::try_from(name).map_err(|_| Error::Name)?;
        if name.ends_with('.') || name.contains('_') {
            return Err(Error::Name);
        }
        // INVARIANT: The caller selects one trust source. Peer certificates
        // can supply intermediates only, even when the selected path fails.
        let at = match trust {
            Trust::Public(moment) => Some(moment),
            _ => None,
        };
        let roots = match trust {
            Trust::Explicit(bytes) => {
                let der = CertificateDer::from(bytes);
                let root =
                    webpki::anchor_from_trusted_cert(&der).map_err(|_| Error::Certificate)?;
                Cow::Owned(vec![root.to_owned()])
            }
            Trust::Mozilla | Trust::Public(_) => Cow::Borrowed(roots::mozilla()?),
        };
        Ok(Self {
            host: ServerName::DnsName(dns.to_owned()),
            roots,
            at,
            status: status::reviewed()?,
        })
    }

    pub fn validate(&self, body: &[u8]) -> Result<CertificateDer<'static>> {
        let mut reader = Reader(body);
        if reader.take(1)? != [0] {
            return Err(Error::Unexpected);
        }
        let mut chain = Reader(reader.long_vector()?);
        reader.finish()?;
        let mut certs = Vec::new();
        while !chain.0.is_empty() {
            // Limit path candidates before webpki does any signature checks.
            if certs.len() == 8 {
                return Err(Error::Limit);
            }
            let der = chain.long_vector()?;
            if der.is_empty() || !chain.vector()?.is_empty() {
                return Err(Error::Certificate);
            }
            certs.push(CertificateDer::from(der));
        }
        let (leaf, intermediates) = certs.split_first().ok_or(Error::Certificate)?;
        let cert = EndEntityCert::try_from(leaf).map_err(|_| Error::Certificate)?;
        // INVARIANT: A public exchange judges validity at the instant that
        // passed the clock policy. Reading again could accept a later step.
        let now = match self.at {
            Some(moment) => moment.unix(),
            None => UnixTime::since_unix_epoch(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|_| Error::Certificate)?,
            ),
        };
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
            None,
            Some(&|path| self.status.check(path)),
        )
        .map_err(|_| Error::Certificate)?;
        cert.verify_is_valid_for_subject_name(&self.host)
            .map_err(|_| Error::Name)?;
        Ok(leaf.clone().into_owned())
    }
}

pub fn verify(leaf: &CertificateDer<'_>, hash: &digest::Digest, body: &[u8]) -> Result<()> {
    let mut reader = Reader(body);
    let algorithm = match reader.short()? {
        P256_SHA256 => algorithms::ECDSA_P256_SHA256,
        P384_SHA384 => algorithms::ECDSA_P384_SHA384,
        PSS_RSAE_SHA256 => algorithms::RSA_PSS_2048_8192_SHA256_LEGACY_KEY,
        PSS_RSAE_SHA384 => algorithms::RSA_PSS_2048_8192_SHA384_LEGACY_KEY,
        _ => return Err(Error::Signature),
    };
    let signature = reader.vector()?;
    reader.finish()?;
    // RFC 8446 §4.4.3 binds this proof to the server role and transcript
    // through Certificate. A valid chain alone does not establish possession.
    let mut signed = vec![0x20; 64];
    signed.extend(b"TLS 1.3, server CertificateVerify\0");
    signed.extend(hash.as_ref());
    let cert = EndEntityCert::try_from(leaf).map_err(|_| Error::Certificate)?;
    cert.verify_signature(algorithm, &signed, signature)
        .map_err(|_| Error::Signature)
}

#[test]
fn invalid_proof_and_certificate_count_are_distinct_failures() {
    let generated = rcgen::generate_simple_self_signed(vec!["fixture.test".into()]).unwrap();
    let der = generated.cert.der();
    let identity = Identity::new("fixture.test", Trust::Explicit(der)).unwrap();
    let hash = digest::digest(&digest::SHA256, b"fixture");
    for scheme in [[4, 3], [4, 1], [8, 4]] {
        let proof = [scheme[0], scheme[1], 0, 1, 0];
        assert_eq!(verify(der, &hash, &proof), Err(Error::Signature));
    }
    for count in [7, 8, 9] {
        // Invalid DER keeps the path check independent of the list bound.
        let list = [0, 0, 1, 0, 0, 0].repeat(count);
        let mut body = vec![0, 0, 0, list.len() as u8];
        body.extend(list);
        let expected = if count > 8 {
            Error::Limit
        } else {
            Error::Certificate
        };
        assert_eq!(identity.validate(&body).err(), Some(expected));
    }
}

#[cfg(test)]
mod rsa;
