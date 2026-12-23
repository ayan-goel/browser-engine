use super::fixtures::Chain;
use crate::certificate::Moment;
use rcgen::CertificateRevocationList;
use rustls_pki_types::{CertificateDer, ServerName, UnixTime};
use webpki::{BorrowedCertRevocationList, CertRevocationList, EndEntityCert, KeyUsage, ring};

mod tests;

// Only two small, full synthetic lists are in scope. Bound the work
// before comparing or parsing bytes, even when the review itself is bad.
const MAX_BYTES: usize = 4096;
const MAX_AGE: u64 = 24 * 60 * 60;

#[derive(Debug, PartialEq)]
enum Refusal {
    Count,
    Size,
    Changed,
    Future,
    Stale,
    Rollback,
    Scope,
    Certificate(webpki::Error),
}

fn path(chain: &Chain) -> [&CertificateDer<'static>; 3] {
    [
        chain.leaf.der(),
        chain.issuer.cert.der(),
        chain.root.cert.der(),
    ]
}

struct Review<'a> {
    approved_path: [CertificateDer<'static>; 3],
    approved: [&'a CertificateRevocationList; 2],
    latest: Option<UnixTime>,
}

impl<'a> Review<'a> {
    fn new(chain: &Chain, approved: [&'a CertificateRevocationList; 2]) -> Self {
        Self {
            approved_path: path(chain).map(Clone::clone),
            approved,
            latest: None,
        }
    }

    fn check(&mut self, chain: &Chain, records: &[&[u8]], at: Moment) -> Result<(), Refusal> {
        let now = at.unix();
        if self.latest.is_some_and(|previous| now < previous) {
            return Err(Refusal::Rollback);
        }
        // Remember even a failed observation. Otherwise an expired list
        // could become usable again by moving the clock back one second.
        self.latest = Some(now);
        let [first, second] = records else {
            return Err(Refusal::Count);
        };
        let first = admit(self.approved[0], first, now)?;
        let second = admit(self.approved[1], second, now)?;
        // INVARIANT: webpki uses the first applicable list. Only one full
        // list per issuer may participate, regardless of input order.
        if first.issuer() == second.issuer() {
            return Err(Refusal::Scope);
        }
        verify(chain, &[&first, &second], now).map_err(Refusal::Certificate)?;
        // INVARIANT: The verifier below requires the sole supplied intermediate
        // and anchor. A valid signature under a reused key cannot transfer
        // the review to another certificate, even at the same instant.
        if path(chain) != self.approved_path.each_ref() {
            return Err(Refusal::Changed);
        }
        Ok(())
    }
}

fn admit<'a>(
    reviewed: &CertificateRevocationList,
    der: &'a [u8],
    now: UnixTime,
) -> Result<CertRevocationList<'a>, Refusal> {
    if der.len() > MAX_BYTES {
        return Err(Refusal::Size);
    }
    // webpki discards thisUpdate. Bind the generator's issue time to
    // exactly the approved bytes, never to caller-provided metadata.
    if der != reviewed.der().as_ref() {
        return Err(Refusal::Changed);
    }
    let issue = u64::try_from(reviewed.params().this_update.unix_timestamp())
        .map_err(|_| Refusal::Stale)?;
    let age = now.as_secs().checked_sub(issue).ok_or(Refusal::Future)?;
    if age >= MAX_AGE {
        return Err(Refusal::Stale);
    }
    let list = CertRevocationList::from(
        BorrowedCertRevocationList::from_der(der).map_err(Refusal::Certificate)?,
    );
    if list.issuing_distribution_point().is_some() {
        return Err(Refusal::Scope);
    }
    Ok(list)
}

fn verify(
    chain: &Chain,
    lists: &[&CertRevocationList<'_>],
    now: UnixTime,
) -> Result<(), webpki::Error> {
    let root = webpki::anchor_from_trusted_cert(chain.root.cert.der())?;
    let cert = EndEntityCert::try_from(chain.leaf.der())?;
    let policy = super::super::reviewed().map_err(|_| webpki::Error::CertDistrusted)?;
    cert.verify_for_usage(
        &[ring::ECDSA_P256_SHA256],
        &[root],
        std::slice::from_ref(chain.issuer.cert.der()),
        now,
        KeyUsage::server_auth(),
        Some(super::strict(lists)?),
        Some(&|path| {
            // A shorter path or a repeated issuer name could leave one
            // approved CRL unused, even with chain checking enabled.
            let mut intermediates = path.intermediate_certificates();
            let issuer = intermediates
                .next()
                .ok_or(webpki::Error::UnknownRevocationStatus)?;
            if intermediates.next().is_some() || issuer.issuer() == path.end_entity().issuer() {
                return Err(webpki::Error::UnknownRevocationStatus);
            }
            policy.check(path)
        }),
    )?;
    cert.verify_is_valid_for_subject_name(&ServerName::try_from("fixture.test").unwrap())
}
