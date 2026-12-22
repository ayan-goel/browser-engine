mod support;

use support::{NAME, Peer, Profile};
use tls::{Error, Handshake};

#[test]
fn independent_server_accepts_client_finished() {
    Peer::new(false, true).connect(NAME).unwrap();
}

#[test]
fn path_name_and_time_are_all_required() {
    let mut peer = Peer::new(false, true);
    peer.root = Peer::new(false, true).root;
    assert_eq!(peer.connect(NAME).err(), Some(Error::Certificate));
    assert_eq!(
        Peer::new(false, true).connect("other.test").err(),
        Some(Error::Name)
    );
    assert_eq!(
        Peer::new(true, true).connect(NAME).err(),
        Some(Error::Certificate)
    );
}

#[test]
fn no_implicit_protocol_fallback() {
    assert_eq!(
        Peer::new(false, false).connect(NAME).err(),
        Some(Error::Negotiation)
    );
}

#[test]
fn terminal_on_record_failure() {
    let mut peer = Peer::new(false, true);
    let (mut client, hello) = Handshake::start(NAME, &peer.root).unwrap();
    peer.deliver(&hello);
    let mut records = peer.outgoing();
    let mut last = records.pop().unwrap();
    for record in records {
        assert!(client.receive(&record).unwrap().is_none());
    }
    *last.last_mut().unwrap() ^= 1;
    assert_eq!(client.receive(&last).err(), Some(Error::Protection));
    assert_eq!(client.receive(&last).err(), Some(Error::Closed));
}

#[test]
fn fragments_reassemble_but_key_transitions_need_record_boundaries() {
    let mut peer = Peer::new(false, true);
    let (mut client, hello) = Handshake::start(NAME, &peer.root).unwrap();
    peer.deliver(&hello);
    let mut records = peer.outgoing().into_iter();
    let server_hello = records.next().unwrap();
    assert_eq!(server_hello[0], 22);
    for byte in &server_hello[5..] {
        assert!(client.receive(&[22, 3, 3, 0, 1, *byte]).unwrap().is_none());
    }
    let completed = records
        .map(|r| client.receive(&r).unwrap())
        .last()
        .unwrap()
        .unwrap();
    peer.deliver(&completed.finished);
    assert!(!peer.server.is_handshaking());
    assert_eq!(client.receive(&server_hello).err(), Some(Error::Closed));

    let (mut second, _) = Handshake::start(NAME, &peer.root).unwrap();
    let mut joined = server_hello;
    joined.push(8);
    let len = (joined.len() - 5) as u16;
    joined[3..5].copy_from_slice(&len.to_be_bytes());
    assert_eq!(second.receive(&joined).err(), Some(Error::Unexpected));
}

#[test]
fn compatibility_records_and_message_lengths_are_bounded() {
    let root = Peer::new(false, true).root;
    let (mut client, _) = Handshake::start(NAME, &root).unwrap();
    let change = [20, 3, 3, 0, 1, 1];
    for _ in 0..256 {
        assert!(client.receive(&change).unwrap().is_none());
    }
    assert_eq!(client.receive(&change).err(), Some(Error::Limit));

    for size in [131071u32, 131072, 131073] {
        let (mut client, _) = Handshake::start(NAME, &root).unwrap();
        let [_, a, b, c] = (size - 4).to_be_bytes();
        let result = client.receive(&[22, 3, 3, 0, 4, 2, a, b, c]);
        if size <= 131072 {
            assert!(result.unwrap().is_none());
            assert_eq!(client.receive(&change).err(), Some(Error::Unexpected));
        } else {
            assert_eq!(result.err(), Some(Error::Limit));
        }
    }
}

#[test]
fn invalid_identity_and_out_of_order_messages_are_rejected() {
    let root = Peer::new(false, true).root;
    for host in ["", "127.0.0.1", "fixture.test.", "a_b.test", "a:test"] {
        assert_eq!(Handshake::start(host, &root).err(), Some(Error::Name));
    }
    assert_eq!(Handshake::start(NAME, &[]).err(), Some(Error::Certificate));
    let (mut client, _) = Handshake::start(NAME, &root).unwrap();
    assert_eq!(
        client.receive(&[22, 3, 3, 0, 4, 20, 0, 0, 0]).err(),
        Some(Error::Unexpected)
    );
    let (cancelled, _) = Handshake::start(NAME, &root).unwrap();
    drop(cancelled);
    Peer::new(false, true).connect(NAME).unwrap();
}

#[test]
fn intermediate_and_server_usage_are_required() {
    use rcgen::ExtendedKeyUsagePurpose::{ClientAuth, ServerAuth};
    for (usage, include_issuer) in [(ClientAuth, true), (ServerAuth, false)] {
        let mut peer = Peer::configured(Profile {
            usage,
            include_issuer,
            ..Profile::default()
        });
        assert_eq!(peer.connect(NAME).err(), Some(Error::Certificate));
    }
}

#[test]
fn server_cannot_select_an_unoffered_suite_or_legacy_session() {
    for (offset, value) in [(34, 1), (36, 2), (37, 1)] {
        let mut peer = Peer::new(false, true);
        let (mut client, hello) = Handshake::start(NAME, &peer.root).unwrap();
        peer.deliver(&hello);
        let mut server_hello = peer.outgoing().remove(0);
        // Skip record and handshake headers. The session identifier length
        // follows the legacy version and random in RFC 8446 §4.1.3.
        assert_eq!(&server_hello[9 + 34..9 + 38], &[0, 0x13, 1, 0]);
        server_hello[9 + offset] = value;
        assert_eq!(
            client.receive(&server_hello).err(),
            Some(Error::Negotiation)
        );
    }
}

#[test]
fn mozilla_policy_rejects_the_private_fixture_chain() {
    assert_eq!(
        Handshake::start_with_mozilla_roots("127.0.0.1").err(),
        Some(Error::Name)
    );
    let mut peer = Peer::new(false, true);
    let (mut client, hello) = Handshake::start_with_mozilla_roots(NAME).unwrap();
    peer.deliver(&hello);
    let failure = peer
        .outgoing()
        .into_iter()
        .find_map(|record| client.receive(&record).err());
    assert_eq!(failure, Some(Error::Certificate));
    assert_eq!(client.receive(&[]).err(), Some(Error::Closed));
}

#[test]
fn p384_chain_and_proof_work_with_p256_key_exchange() {
    Peer::configured(Profile {
        algorithm: &rcgen::PKCS_ECDSA_P384_SHA384,
        ..Profile::default()
    })
    .connect(NAME)
    .unwrap();
}
