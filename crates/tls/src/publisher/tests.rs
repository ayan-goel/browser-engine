use super::*;
use rustls::{ServerConfig, ServerConnection, pki_types::PrivatePkcs8KeyDer};
use std::io::{Read, Write};

fn instant() -> SystemTime {
    SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_798_761_600)
}

fn channel() -> (Publisher, ServerConnection, Vec<u8>) {
    // The test root exists only inside this unit test. The public constructor
    // accepts only anchors shared by the system and the reviewed set.
    let file = SecurityFile::Logs;
    let (host, _) = file.endpoint().unwrap();
    let cert = rcgen::generate_simple_self_signed(vec![host.to_owned()]).unwrap();
    let (handshake, hello) = Handshake::start(host, cert.cert.der()).unwrap();
    let key = PrivatePkcs8KeyDer::from(cert.key_pair.serialize_der());
    #[expect(deprecated, reason = "Match the browser's P-256 negotiation.")]
    let mut config =
        ServerConfig::builder_with_provider(rustls::crypto::ring::default_provider().into())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.cert.der().clone()], key.into())
            .unwrap();
    config.alpn_protocols.push(b"http/1.1".to_vec());
    let server = ServerConnection::new(config.into()).unwrap();
    (
        Publisher {
            file,
            started: instant(),
            now: instant,
            state: Some(State::Connecting(Box::new(handshake))),
        },
        server,
        hello,
    )
}

fn deliver(server: &mut ServerConnection, mut data: &[u8]) {
    while !data.is_empty() {
        assert!(server.read_tls(&mut data).unwrap() > 0);
        server.process_new_packets().unwrap();
    }
}

fn flight(server: &mut ServerConnection) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    while server.wants_write() {
        server.write_tls(&mut out).unwrap();
    }
    let mut pending = out.as_slice();
    let mut records = vec![];
    while !pending.is_empty() {
        let (first, next) = pending.split_at(crate::record_len(pending).unwrap());
        records.push(first.to_vec());
        pending = next;
    }
    records
}

#[test]
fn only_the_fixed_get_follows_finished_and_close_is_terminal() {
    let (mut client, mut server, hello) = channel();
    deliver(&mut server, &hello);
    let mut records = flight(&mut server);
    let finished = records.pop().unwrap();
    for packet in records {
        assert!(matches!(
            client.receive(&packet),
            Ok(UpdateRecord::Continue)
        ));
    }
    let UpdateRecord::Send(request) = client.receive(&finished).unwrap() else {
        panic!("expected GET")
    };
    deliver(&mut server, &request);
    let mut plain = [0; 512];
    let n = server.reader().read(&mut plain).unwrap();
    assert_eq!(&plain[..n], b"GET /ct/log_list/current_log_list.json HTTP/1.1\r\nHost: valid.apple.com\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n");
    server.writer().write_all(b"response").unwrap();
    server.send_close_notify();
    let mut seen = vec![];
    let mut closed = false;
    for packet in flight(&mut server) {
        match client.receive(&packet).unwrap() {
            UpdateRecord::Received(bytes) => seen.extend(bytes),
            UpdateRecord::Close(bytes) => {
                deliver(&mut server, &bytes);
                closed = true;
            }
            _ => panic!("unexpected publisher transition"),
        }
    }
    assert!(closed);
    assert_eq!(seen, b"response");
    assert!(matches!(client.receive(&[]), Err(Error::Closed)));
}

#[test]
fn failed_proof_never_releases_a_request() {
    let (mut client, mut server, hello) = channel();
    deliver(&mut server, &hello);
    let mut records = flight(&mut server);
    let mut last = records.pop().unwrap();
    for packet in records {
        assert!(matches!(
            client.receive(&packet),
            Ok(UpdateRecord::Continue)
        ));
    }
    let original = last.clone();
    *last.last_mut().unwrap() ^= 1;
    assert!(client.receive(&last).is_err());
    assert!(matches!(client.receive(&original), Err(Error::Closed)));
}
