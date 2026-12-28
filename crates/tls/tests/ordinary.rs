//! Links the library as the broker does, without its unit-test code.
use tls::{Error, Handshake, Moment, Trust};

/// Keep the one-page variant out of normal builds. Require explicit review
/// of any new trust source by keeping this match exhaustive.
#[cfg(not(all(feature = "trial-evidence", trial_evidence)))]
fn source(trust: &Trust<'_>) -> &'static str {
    match trust {
        Trust::Explicit(_) => "explicit",
        Trust::Mozilla => "mozilla",
        Trust::Public(_) => "public",
        Trust::Browser(_) => "verified snapshot",
    }
}

#[cfg(not(all(feature = "trial-evidence", trial_evidence)))]
#[test]
fn an_ordinary_build_has_no_compiled_bundle_or_default_snapshot() {
    assert_eq!(
        tls::BrowserTrust::load(b"{}", 0, &[]).err(),
        Some(Error::Certificate)
    );
    assert_eq!(source(&Trust::Mozilla), "mozilla");
}

/// Both switches still leave the bundle that a person has to review.
#[cfg(all(feature = "trial-evidence", trial_evidence))]
#[test]
fn a_trial_build_without_a_review_cannot_open() {
    let opened = tls::Trial::open(std::time::SystemTime::now);
    assert_eq!(opened.err(), Some(Error::Certificate));
}

#[test]
fn public_trust_still_starts_only_inside_the_reviewed_window() {
    let start = std::time::UNIX_EPOCH;
    assert_eq!(Moment::check(start).err(), Some(Error::Clock));
    let inside = start + std::time::Duration::from_secs(1_798_761_600);
    let at = Moment::check(inside).unwrap();
    assert!(Handshake::begin("fixture.test", Trust::Public(at)).is_ok());
}
