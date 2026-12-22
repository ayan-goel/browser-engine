mod support;

use std::io::{Read, Write};
use support::{NAME, Peer};
use tls::{Error, Session};

fn connected() -> (Peer, Session) {
    let mut peer = Peer::new(false, true);
    let session = peer.connect(NAME).unwrap().session;
    (peer, session)
}

#[test]
fn http_exchange_and_server_first_shutdown() {
    let (mut peer, mut session) = connected();
    let request = b"GET / HTTP/1.1\r\nHost: fixture.test\r\nConnection: close\r\n\r\n";
    for chunk in request.chunks(15) {
        peer.deliver(&session.send(chunk).unwrap());
    }
    let mut read = vec![0; request.len()];
    peer.server.reader().read_exact(&mut read).unwrap();
    assert_eq!(read, request);

    let mut response = b"HTTP/1.1 200 OK\r\nContent-Length: 1024\r\n\r\n".to_vec();
    response.extend([b'x'; 1024]);
    peer.server.writer().write_all(&response).unwrap();
    peer.server.send_close_notify();
    let mut records = peer.outgoing();
    assert!(records.len() > 2);
    let close = records.pop().unwrap();
    let mut data = Vec::new();
    for record in records {
        data.extend(session.receive(&record).unwrap().unwrap());
    }
    assert_eq!(data, response);
    assert_eq!(session.receive(&close).unwrap(), None);
    peer.deliver(&session.close().unwrap());
    assert_eq!(peer.server.reader().read(&mut [0]).unwrap(), 0);
    session.eof().unwrap();
}

#[test]
fn client_first_shutdown_preserves_unread_authenticated_data() {
    let (mut peer, mut session) = connected();
    peer.server.writer().write_all(b"last").unwrap();
    peer.deliver(&session.close().unwrap());
    peer.server.send_close_notify();
    let records = peer.outgoing();
    assert_eq!(records.len(), 2);
    assert_eq!(
        session.receive(&records[0]).unwrap(),
        Some(b"last".to_vec())
    );
    assert_eq!(session.receive(&records[1]).unwrap(), None);
    session.eof().unwrap();
}

#[test]
fn eof_without_close_is_truncation() {
    let (_peer, session) = connected();
    assert_eq!(session.eof(), Err(Error::Truncated));
}

#[test]
fn record_order_and_terminal_errors() {
    let (mut peer, mut session) = connected();
    peer.server.writer().write_all(b"first").unwrap();
    let record = peer.outgoing().remove(0);
    assert_eq!(session.receive(&record).unwrap(), Some(b"first".to_vec()));
    assert_eq!(session.receive(&record), Err(Error::Protection));
    assert_eq!(session.send(b"again"), Err(Error::Closed));
    assert_eq!(session.close(), Err(Error::Closed));
}

#[test]
fn unsupported_key_update_terminates_both_directions() {
    let (mut peer, mut session) = connected();
    peer.server.refresh_traffic_keys().unwrap();
    let record = peer.outgoing().remove(0);
    assert_eq!(session.receive(&record), Err(Error::Unexpected));
    assert_eq!(session.send(b"again"), Err(Error::Closed));
}

#[test]
fn plaintext_limits_and_record_budget() {
    let (mut peer, mut session) = connected();
    for len in [16383, 16384] {
        let data = vec![42; len];
        peer.deliver(&session.send(&data).unwrap());
        let mut received = vec![0; len];
        peer.server.reader().read_exact(&mut received).unwrap();
        assert_eq!(received, data);
    }
    assert_eq!(session.send(&[0; 16385]), Err(Error::Length));
    assert_eq!(session.send(&[]), Err(Error::Closed));

    let (_, mut session) = connected();
    for _ in 0..4096 {
        session.send(&[]).unwrap();
    }
    assert_eq!(session.close(), Err(Error::Limit));
}

#[test]
fn peer_tickets_never_reach_application_data() {
    for count in [7, 8, 9] {
        let mut peer = Peer::configured(support::Profile {
            tickets: count,
            ..Default::default()
        });
        let mut session = peer.connect(NAME).unwrap().session;
        let tickets = peer.outgoing();
        // The peer packs multiple messages into each 256-byte record and
        // splits tickets across records. Ensure issuance was actually triggered.
        assert!((2..count).contains(&tickets.len()));
        let result = tickets.into_iter().try_for_each(|record| {
            let plain = session.receive(&record)?;
            assert_eq!(plain, Some(Vec::new()));
            Ok(())
        });
        if count > 8 {
            assert_eq!(result, Err(Error::Limit));
            assert_eq!(session.send(b"request"), Err(Error::Closed));
            continue;
        }
        result.unwrap();
        peer.deliver(&session.send(b"request").unwrap());
        let mut request = [0; 7];
        peer.server.reader().read_exact(&mut request).unwrap();
        assert_eq!(&request, b"request");
        peer.server.writer().write_all(b"response").unwrap();
        peer.server.send_close_notify();
        let records = peer.outgoing();
        assert_eq!(records.len(), 2);
        assert_eq!(
            session.receive(&records[0]).unwrap(),
            Some(b"response".to_vec())
        );
        assert_eq!(session.receive(&records[1]).unwrap(), None);
        session.eof().unwrap();
    }
}
