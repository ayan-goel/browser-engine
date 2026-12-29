use super::*;
use crate::{Moment, record_len};
use rcgen::{BasicConstraints, CertificateParams, CertifiedKey, DnType, IsCa, KeyPair};
use rustls::{ServerConfig, ServerConnection, pki_types::PrivatePkcs8KeyDer};
use std::time::{Duration, UNIX_EPOCH};

mod trial;

const NAME: &str = "fixture.test";

fn peer(chain: Vec<CertificateDer<'static>>, key: &KeyPair, mut hello: &[u8]) -> Vec<u8> {
    #[expect(deprecated, reason = "Match the offline client's P-256 profile.")]
    let mut config =
        ServerConfig::builder_with_provider(rustls::crypto::ring::default_provider().into())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(chain, PrivatePkcs8KeyDer::from(key.serialize_der()).into())
            .unwrap();
    config.alpn_protocols.push(b"http/1.1".to_vec());
    let mut server = ServerConnection::new(config.into()).unwrap();
    server.read_tls(&mut hello).unwrap();
    server.process_new_packets().unwrap();
    let mut reply = vec![];
    while server.wants_write() {
        server.write_tls(&mut reply).unwrap();
    }
    reply
}

fn exchange(
    name: &str,
    creds: &CertifiedKey,
    root: &[u8],
    trust: Trust<'_>,
) -> Result<Authenticated> {
    let chain = vec![creds.cert.der().clone()];
    exchange_chain(name, chain, &creds.key_pair, root, trust)
}

fn exchange_chain(
    name: &str,
    chain: Vec<CertificateDer<'static>>,
    key: &KeyPair,
    root: &[u8],
    trust: Trust<'_>,
) -> Result<Authenticated> {
    let substitute = !matches!(trust, Trust::Explicit(_));
    let (mut client, hello) = Handshake::begin(name, trust)?;
    // Isolate the status veto from unknown-root failure. Only this test
    // can substitute the ephemeral anchor inside a fresh client flight.
    if substitute {
        let flight = client.0.as_mut().unwrap();
        flight.identity.use_fixture_root(root);
    }
    let bytes = peer(chain, key, &hello);
    let mut rest = bytes.as_slice();
    while !rest.is_empty() {
        let (record, next) = rest.split_at(record_len(rest).unwrap());
        match client.receive(record) {
            Ok(None) => rest = next,
            Ok(Some(session)) => return Ok(session),
            Err(error) => {
                assert_eq!(client.receive(record).err(), Some(Error::Closed));
                return Err(error);
            }
        }
    }
    panic!("server flight ended without a decision");
}

#[test]
fn public_hops_never_release_a_session_for_path_and_name_alone() {
    // Each new hop has the same DNS name and a fresh peer key. Pin the
    // trusted clock inside the root window without changing its bounds.
    let at = Moment::check(UNIX_EPOCH + Duration::from_secs(1_798_000_000)).unwrap();
    let signer = KeyPair::generate().unwrap();
    let mut ca = CertificateParams::default();
    ca.distinguished_name.push(DnType::CommonName, "Fixture CA");
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca = ca.self_signed(&signer).unwrap();
    let root = ca.der();
    for _ in 0..2 {
        let key_pair = KeyPair::generate().unwrap();
        let cert = CertificateParams::new(vec![NAME.into()])
            .unwrap()
            .signed_by(&key_pair, &ca, &signer)
            .unwrap();
        let creds = CertifiedKey { cert, key_pair };
        exchange(NAME, &creds, root, Trust::Explicit(root)).unwrap();
        exchange(NAME, &creds, root, Trust::Mozilla).unwrap();
        assert_eq!(
            exchange("other.test", &creds, root, Trust::Public(at)).err(),
            Some(Error::Name)
        );
        assert_eq!(
            exchange(NAME, &creds, root, Trust::Public(at)).err(),
            Some(Error::Certificate)
        );
    }
}

#[test]
fn one_snapshot_authenticates_independent_tls_sessions() {
    let site = crate::certificate::Site::new();
    let data = site.trust();
    for host in ["one.test", "two.test"] {
        let (leaf, issuer, root) = site.peer(host);
        let connect = |name| {
            exchange_chain(
                name,
                vec![leaf.cert.der().clone(), issuer.clone()],
                &leaf.key_pair,
                root,
                Trust::Browser(data.clone()),
            )
        };
        connect(host).unwrap();
        assert_eq!(connect("wrong.test").err(), Some(Error::Name));
    }
}

#[test]
fn system_policy_requires_both_checks_for_each_handshake() {
    use std::sync::OnceLock;
    static EXPECTED: OnceLock<[Vec<u8>; 3]> = OnceLock::new();
    let site = crate::certificate::Site::new();
    let (leaf, issuer, root) = site.peer(NAME);
    let leaf_der = leaf.cert.der();
    EXPECTED
        .set([leaf_der.to_vec(), issuer.to_vec(), root.to_vec()])
        .unwrap();
    let moment = |seconds| Moment::check(UNIX_EPOCH + Duration::from_secs(seconds)).unwrap();
    let at = moment(1_798_848_000);
    let connect = |name, when, evaluate: crate::certificate::SystemCheck| {
        exchange_chain(
            name,
            vec![leaf_der.clone(), issuer.clone()],
            &leaf.key_pair,
            root,
            Trust::System(when, evaluate),
        )
    };
    let accept = |dns: &str, chain: &[&[u8]]| {
        let [a, b, anchor] = EXPECTED.get().unwrap();
        assert_eq!(dns, NAME);
        assert_eq!(chain, [a.as_slice(), b.as_slice()]);
        Some(anchor.clone())
    };
    connect(NAME, at, accept).unwrap();
    assert_eq!(
        connect(NAME, at, |_, _| None).err(),
        Some(Error::Certificate)
    );
    assert_eq!(
        connect(NAME, at, |_, _| Some(vec![0])).err(),
        Some(Error::Certificate)
    );
    assert_eq!(
        connect(NAME, at, |_, _| Some(EXPECTED.get().unwrap()[1].clone())).err(),
        Some(Error::Certificate)
    );
    // A bad name or date must stop at webpki even with a willing platform.
    let never = |_: &str, _: &[&[u8]]| panic!("unverified path reached the system");
    assert_eq!(connect("wrong.test", at, never).err(), Some(Error::Name));
    assert_eq!(
        connect(NAME, moment(1_798_000_000), never).err(),
        Some(Error::Certificate)
    );
    assert_eq!(
        exchange(NAME, &leaf, root, Trust::System(at, never)).err(),
        Some(Error::Certificate)
    );
}
