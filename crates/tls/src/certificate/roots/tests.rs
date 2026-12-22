use super::{excluded, reviewed};
use crate::Error;
use crate::certificate::{Identity, Trust};
use rustls_pki_types::{CertificateDer, TrustAnchor, pem::PemObject};
use webpki_roots::TLS_SERVER_ROOTS;

fn dated_anchors() -> Vec<TrustAnchor<'static>> {
    // Derive the exclusions independently from the reviewed public certificates.
    // This catches a pin for the wrong key even if the retained count matches.
    CertificateDer::pem_slice_iter(include_bytes!("../../../tests/dated-roots.pem"))
        .map(|der| {
            webpki::anchor_from_trusted_cert(&der.unwrap())
                .unwrap()
                .to_owned()
        })
        .collect()
}

#[test]
fn only_the_three_dated_anchors_are_removed() {
    let dated = dated_anchors();
    assert_eq!(dated.len(), 3);
    assert_eq!(TLS_SERVER_ROOTS.len(), 112);
    let bundled = Identity::new("fixture.test", Trust::Mozilla).unwrap();
    for root in &dated {
        assert!(TLS_SERVER_ROOTS.contains(root));
        assert!(
            bundled
                .roots
                .iter()
                .all(|kept| kept.subject_public_key_info != root.subject_public_key_info)
        );
    }
    let expected = TLS_SERVER_ROOTS.iter().filter(|root| !dated.contains(root));
    assert_eq!(bundled.roots.len(), 109);
    assert!(bundled.roots.iter().eq(expected));
    let mut constraints = bundled
        .roots
        .iter()
        .filter_map(|root| root.name_constraints.as_deref());
    assert_eq!(
        constraints.next(),
        Some(b"\xa0\x070\x05\x82\x03.tr".as_slice())
    );
    assert_eq!(constraints.next(), None);
}

#[test]
fn public_identity_matches_the_independently_reviewed_subset() {
    use crate::Moment;
    use std::time::{Duration, UNIX_EPOCH};

    // ADR 102 derives this digest from the public records after excluding
    // dated keys. Fix the instant inside the original review window so a
    // stale real clock cannot turn a membership check into a clock failure.
    let at = UNIX_EPOCH + Duration::from_secs(1_798_000_000);
    let trust = Trust::Public(Moment::check(at).unwrap());
    let public = Identity::new("fixture.test", trust).unwrap();
    let ordinary = Identity::new("fixture.test", Trust::Mozilla).unwrap();
    assert_eq!(public.roots, ordinary.roots);
    let digest = super::fingerprint(&public.roots);
    let hex: String = digest
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(
        hex,
        "426f75f36477a7dd48557b780ca31415e65cc9a9c7dd7c374fffc2a1b89b0745"
    );
}

#[test]
fn trust_sources_are_exclusive() {
    let der = rcgen::generate_simple_self_signed(vec!["fixture.test".into()]).unwrap();
    let private = Identity::new("fixture.test", Trust::Explicit(der.cert.der())).unwrap();
    let bundled = Identity::new("fixture.test", Trust::Mozilla).unwrap();
    let expected = webpki::anchor_from_trusted_cert(der.cert.der()).unwrap();
    assert_eq!(&*private.roots, &[expected]);
    assert!(!bundled.roots.contains(&private.roots[0]));
}

#[test]
fn list_order_does_not_choose_trust() {
    let mut snapshot = TLS_SERVER_ROOTS.to_vec();
    snapshot.reverse();
    let anchors = reviewed(&snapshot).unwrap();
    let ordinary = Identity::new("fixture.test", Trust::Mozilla).unwrap();
    assert!(anchors.iter().eq(ordinary.roots.iter().rev()));
}

#[test]
fn renamed_keys_still_match_and_the_changed_snapshot_is_rejected() {
    for mut root in dated_anchors() {
        let mut snapshot = TLS_SERVER_ROOTS.to_vec();
        let index = snapshot.iter().position(|entry| *entry == root).unwrap();
        root.subject = rustls_pki_types::Der::from_slice(b"renamed");
        assert!(excluded(&root));
        snapshot[index] = root;
        assert_eq!(reviewed(&snapshot).unwrap_err(), Error::Certificate);
    }
}

#[test]
fn unreviewed_membership_keys_and_constraints_fail_closed() {
    let mut snapshot = TLS_SERVER_ROOTS.to_vec();
    snapshot.push(snapshot[0].clone());
    assert_eq!(reviewed(&snapshot).unwrap_err(), Error::Certificate);
    snapshot.pop();
    assert_eq!(reviewed(&snapshot[1..]).unwrap_err(), Error::Certificate);

    let mut replaced = snapshot.clone();
    replaced[0] = replaced[1].clone();
    assert_eq!(reviewed(&replaced).unwrap_err(), Error::Certificate);
    let mut changed = snapshot.clone();
    changed[0].subject_public_key_info = changed[1].subject_public_key_info.clone();
    assert_eq!(reviewed(&changed).unwrap_err(), Error::Certificate);
    let constrained = snapshot
        .iter_mut()
        .find(|entry| entry.name_constraints.is_some())
        .unwrap();
    constrained.name_constraints = None;
    assert_eq!(reviewed(&snapshot).unwrap_err(), Error::Certificate);
}
