use crate::{Error, Result};
use rustls_pki_types::UnixTime;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// 2026-12-22 04:59 UTC, the root comparison in ADR 054. This build did not
// exist earlier, so an earlier clock is wrong and could revive an expired
// certificate. Advance this value only together with a new root review.
const REVIEWED: Duration = Duration::from_secs(1_797_915_540);

// Roots gain distrust dates between releases and nothing updates a compiled
// set. Stop after one quarter, even on a correct clock. A clock wrong by
// more than this is refused by the same check.
const MAX_AGE: Duration = Duration::from_secs(90 * 24 * 60 * 60);

/// A wall clock reading inside the reviewed trust window. Both a wrong clock
/// and a stale build fail closed before any lookup or connection.
#[derive(Clone, Copy, Debug)]
pub struct Moment(UnixTime);

impl Moment {
    pub fn check(now: SystemTime) -> Result<Self> {
        let elapsed = now.duration_since(UNIX_EPOCH).map_err(|_| Error::Clock)?;
        if !(REVIEWED..=REVIEWED + MAX_AGE).contains(&elapsed) {
            return Err(Error::Clock);
        }
        Ok(Self(UnixTime::since_unix_epoch(elapsed)))
    }

    pub(super) fn unix(self) -> UnixTime {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Identity, Trust, admission::Refusal};
    use super::*;

    // Fixed instants keep these checks valid after the trust window closes.
    fn at(elapsed: Duration) -> SystemTime {
        UNIX_EPOCH + elapsed
    }

    #[test]
    fn only_the_reviewed_window_is_plausible() {
        let tick = Duration::from_micros(1);
        let end = REVIEWED + MAX_AGE;
        for good in [REVIEWED, REVIEWED + tick, end - tick, end] {
            assert!(Moment::check(at(good)).is_ok());
        }
        let year = Duration::from_secs(366 * 24 * 60 * 60);
        for bad in [Duration::ZERO, REVIEWED - tick, end + tick, end + year] {
            assert_eq!(Moment::check(at(bad)).unwrap_err(), Error::Clock);
        }
        let before_epoch = UNIX_EPOCH - Duration::from_secs(1);
        assert_eq!(Moment::check(before_epoch).unwrap_err(), Error::Clock);
    }

    #[test]
    fn validity_uses_the_checked_moment_and_public_trust_has_no_fallback() {
        let mut params = rcgen::CertificateParams::new(vec!["fixture.test".into()]).unwrap();
        // The leaf covers the first half of January 2027 only.
        params.not_before = rcgen::date_time_ymd(2027, 1, 1);
        params.not_after = rcgen::date_time_ymd(2027, 1, 15);
        let key = rcgen::KeyPair::generate().unwrap();
        let cert = params.self_signed(&key).unwrap();
        let der = cert.der();
        let mut body = vec![0];
        body.extend(&((der.len() + 5) as u32).to_be_bytes()[1..]);
        body.extend(&(der.len() as u32).to_be_bytes()[1..]);
        body.extend(der.as_ref());
        body.extend([0, 0]);
        let day = Duration::from_secs(24 * 60 * 60);
        let identity = Identity::new("fixture.test", Trust::Explicit(der)).unwrap();
        let leaf = webpki::EndEntityCert::try_from(der).unwrap();
        for (days, valid) in [(0, false), (15, true), (40, false)] {
            let moment = Moment::check(at(REVIEWED + day * days)).unwrap();
            assert_eq!(
                identity
                    .verify_server(&leaf, &[], moment.unix(), None)
                    .is_ok(),
                valid
            );
            let mut public = Identity::new("fixture.test", Trust::Public(moment)).unwrap();
            assert_eq!(public.validate(&body).err(), Some(Error::Certificate));
            if valid {
                assert_eq!(
                    public.admit(&leaf, &[]),
                    Err(Refusal::Certificate(webpki::Error::UnknownIssuer))
                );
            }
            // Missing status and invalid dates have the same wire error.
            // Check their causes with the sole fixture anchor installed.
            public.use_fixture_root(der);
            let Err(Refusal::Certificate(error)) = public.admit(&leaf, &[]) else {
                panic!("expected a certificate refusal");
            };
            match days {
                0 => assert!(matches!(error, webpki::Error::CertNotValidYet { .. })),
                15 => assert_eq!(error, webpki::Error::UnknownRevocationStatus),
                _ => assert!(matches!(error, webpki::Error::CertExpired { .. })),
            }
        }
    }
}
