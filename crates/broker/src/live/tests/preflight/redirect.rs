use super::*;

#[test]
fn a_controlled_redirect_never_carries_private_trust_to_the_next_hop() {
    for cancelled in [false, true] {
        let mut broker = Broker::public();
        let first = plan(&mut broker);
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let [start, redirect] = Peer::matching(tls_peer::Profile::default());
        let mut original = Memory::with_peer(start);
        original.redirect = true;
        let anchor = original.peer.root.clone();

        // Only the first synthetic hop has a test root. The successor
        // must use production admission, even on this same DNS name.
        let result = drive_with(
            &mut broker,
            first,
            clocks(&Duration::default, &stop),
            &mut original,
            Ok(tls::Trust::Explicit(&anchor)),
        );
        assert!(
            matches!(result.result, Ok(Completion::Redirect(_))),
            "outcome: {:?} length {}",
            result.result,
            original.plaintext.len()
        );
        assert_eq!(original.plaintext, GET);
        let next = broker.dispatch().unwrap().ticket;
        assert_ne!(first, next);
        assert_eq!(first.request(), next.request());

        let mut second = Memory::with_peer(redirect);
        second.answers = vec!["93.184.216.35".parse().unwrap()];
        if cancelled {
            second.on_read = Some(stop.clone());
        }
        let result = drive(
            &mut broker,
            next,
            clocks(&Duration::default, &stop),
            &mut second,
        );
        let expected = if cancelled {
            Error::Cancelled
        } else {
            Error::Exchange(transport::Error::Tls(tls::Error::Certificate))
        };
        assert_eq!(result.result.unwrap_err(), expected);
        assert_eq!(
            (second.resolutions, second.connections, second.writes),
            (1, 1, 1)
        );
        assert_eq!(second.peer.server.server_name(), Some("fixture.test"));
        assert!(second.peer.server.is_handshaking());
        assert_eq!(broker.remaining(next), Err(BrokerError::Stale));
        assert!(broker.dispatch().is_none());
    }
}
