//! Exercise the dormant public entry point with no system resolver or socket.
use super::*;
use std::collections::VecDeque;
use std::io::Read;

struct Memory {
    answers: Vec<IpAddr>,
    resolutions: usize,
    connections: usize,
    writes: usize,
    peer: Peer,
    pending: VecDeque<u8>,
}

impl Memory {
    fn new() -> Self {
        Self {
            answers: vec![PUBLIC_PIN.parse().unwrap()],
            resolutions: 0,
            connections: 0,
            writes: 0,
            peer: Peer::new(false, true),
            pending: VecDeque::new(),
        }
    }

    fn refusal(&mut self, wall: SystemTime) -> Error {
        let mut broker = Broker::public();
        let ticket = plan(&mut broker);
        let stop = AtomicBool::new(false);
        let clocks = Clocks {
            wall,
            ..clocks(&Duration::default, &stop)
        };
        let result = drive(&mut broker, ticket, clocks, self);
        assert_eq!(broker.remaining(ticket), Err(BrokerError::Stale));
        result.result.unwrap_err()
    }
}

impl PublicIo for Memory {
    fn resolve(&mut self, host: &str, _: Duration) -> io::Result<Vec<IpAddr>> {
        assert_eq!(host, "fixture.test");
        self.resolutions += 1;
        Ok(self.answers.clone())
    }

    fn tcp(&mut self, pinned: SocketAddr, _: Duration) -> io::Result<impl Channel + '_> {
        self.connections += 1;
        assert_eq!(pinned, SocketAddr::new(self.answers[0], 443));
        Ok(self)
    }
}

impl Channel for &mut Memory {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        Ok(SocketAddr::new(self.answers[0], 443))
    }

    fn send(&mut self, bytes: &[u8], _: Duration) -> io::Result<usize> {
        self.writes += 1;
        // A refused chain permits only the initial handshake record on the wire.
        assert_eq!(bytes.first(), Some(&22));
        assert_eq!(tls::record_len(bytes).unwrap(), bytes.len());
        self.peer.deliver(bytes);
        self.pending
            .extend(self.peer.outgoing().into_iter().flatten());
        Ok(bytes.len())
    }

    fn receive(&mut self, bytes: &mut [u8], _: Duration) -> io::Result<(usize, SocketAddr)> {
        Ok((self.pending.read(bytes)?, self.peer_addr()?))
    }
}

#[test]
fn public_driver_rejects_a_private_chain_after_only_client_hello() {
    let mut io = Memory::new();
    assert_eq!(
        io.refusal(plausible()),
        Error::Exchange(transport::Error::Tls(tls::Error::Certificate))
    );
    assert_eq!((io.resolutions, io.connections, io.writes), (1, 1, 1));
    assert_eq!(io.peer.server.server_name(), Some("fixture.test"));
    assert!(io.peer.server.is_handshaking());
}

#[test]
fn dated_build_stops_before_resolution_at_both_edges() {
    // One nanosecond outside each ADR 093 boundary must prevent even DNS.
    let tick = Duration::from_nanos(1);
    let start = UNIX_EPOCH + Duration::from_secs(1_797_915_540);
    let end = start + Duration::from_secs(90 * 86_400);
    for wall in [start - tick, end + tick] {
        let mut io = Memory::new();
        assert_eq!(
            io.refusal(wall),
            Error::Exchange(transport::Error::Tls(tls::Error::Clock))
        );
        assert_eq!((io.resolutions, io.connections, io.writes), (0, 0, 0));
    }
    // Include globally reachable protocol services in a mixed answer set.
    // A good first answer cannot excuse a later exclusion in either family.
    for wall in [start, end] {
        for special in ["192.31.196.1", "2620:4f:8000::1"] {
            let mut io = Memory::new();
            io.answers.push(special.parse().unwrap());
            assert_eq!(
                io.refusal(wall),
                Error::Broker(BrokerError::Request(RequestError::Url(
                    UrlError::ForbiddenAddress
                )))
            );
            assert_eq!((io.resolutions, io.connections, io.writes), (1, 0, 0));
        }
    }
}
