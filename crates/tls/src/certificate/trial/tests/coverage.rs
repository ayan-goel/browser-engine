//! The evidence covers one name and one exact pair of issuers.
use super::*;
use crate::wire::{message, vector};
use rcgen::{CertificateParams, KeyPair};
use webpki::Error as Path;

fn uncovered() -> std::result::Result<(), admission::Refusal> {
    Err(admission::Refusal::Certificate(
        Path::UnknownRevocationStatus,
    ))
}

#[test]
fn another_name_never_reaches_a_handshake() {
    let trial = Approved::new().trial();
    for name in ["other.test", "www.fixture.test", "fixture.test."] {
        let refused = Identity::new(name, Trust::Trial(trial.clone())).err();
        assert_eq!(refused, Some(Error::Name));
    }
}

#[test]
fn a_reissued_authority_is_not_the_reviewed_one() {
    let approved = Approved::new();
    // The same name and key in a certificate nobody reviewed. Its signature
    // on the leaf and its revocation list would both still verify.
    let Chain {
        root,
        issuer: authority,
        ..
    } = &approved.chain;
    let mut params = authority.cert.params().clone();
    params.serial_number = Some(8_u64.into());
    let reissued = params
        .signed_by(&authority.key, &root.cert, &root.key)
        .unwrap();
    let chain = [approved.leaf.cert.der().clone(), reissued.der().clone()];
    assert_eq!(approved.admit_chain(&approved.trial(), &chain), uncovered());
}

#[test]
fn a_path_through_another_root_or_without_the_authority_is_refused() {
    let approved = Approved::new();
    // The same root name with another key, so only the anchor's key tells the
    // reviewed root apart from the one this path ends at.
    let other = Chain::new().root;
    let trial = {
        let mut material = approved.material();
        material.issuers[0] = issuer(other.cert.der(), other.current().der());
        Trial::with(material, supplied)
    };
    // webpki stops at the foreign list's signature before the path rule.
    assert_eq!(
        approved.admit(&trial),
        Err(admission::Refusal::Certificate(
            Path::InvalidCrlSignatureForPublicKey
        ))
    );
    // Without any lists the path rule alone must refuse the same root.
    let mut identity = Identity::new("fixture.test", Trust::Trial(trial)).unwrap();
    identity.use_fixture_root(approved.root());
    let chain = approved.presented();
    let leaf = EndEntityCert::try_from(&chain[0]).unwrap();
    let at = Moment::check(Approved::instant()).unwrap();
    let path = identity.verify_server(&leaf, &chain[1..], at.unix(), None);
    assert_eq!(path.map(|_| ()), uncovered());

    // A leaf directly under the reviewed root skips the reviewed authority.
    let Chain { root, .. } = &approved.chain;
    let direct = CertificateParams::new(vec!["fixture.test".into()])
        .unwrap()
        .signed_by(&KeyPair::generate().unwrap(), &root.cert, &root.key)
        .unwrap();
    let result = approved.admit_chain(&approved.trial(), &[direct.der().clone()]);
    assert_eq!(result, uncovered());
}

#[test]
fn the_same_certificate_message_is_refused_without_the_bundle() {
    let approved = Approved::new();
    let mut entries = Vec::new();
    for der in approved.presented() {
        entries.push(0);
        entries.extend(vector(&der).unwrap());
        entries.extend([0, 0]);
    }
    let body = message(0, &entries).unwrap();
    let at = Moment::check(Approved::instant()).unwrap();
    for (trust, expected) in [
        (Trust::Trial(approved.trial()), None),
        (Trust::Public(at), Some(Error::Certificate)),
    ] {
        let mut identity = Identity::new("fixture.test", trust).unwrap();
        identity.use_fixture_root(approved.root());
        assert_eq!(identity.validate(&body).err(), expected);
    }
}
