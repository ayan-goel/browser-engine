//! One planned hop through the real scheduler, DNS parser, TLS and HTTP.
use super::site::{Act, Step};
use super::support::{Fault, Memory, Peer, Profile};
use broker::{Channel, ControlledIo, Controls, Outcome};
use resources::broker::{Broker, Dispatch};
use std::cell::Cell;
use std::io;
use std::net::{Ipv6Addr, SocketAddr};
use std::time::{Duration, Instant};

const PINNED: ([u8; 4], u16) = ([93, 184, 216, 34], 443);

pub fn drive(
    broker: &mut Broker,
    work: &Dispatch,
    step: Step,
    ids: [u16; 2],
    start: &Instant,
) -> Outcome {
    if matches!(step.act, Act::Hold) {
        // Long enough that only Stop or a lost owner can end it in a test.
        std::thread::sleep(Duration::from_secs(60));
        std::process::exit(1);
    }
    // A connection carries at most 4,096 records. A body near the page total
    // needs records of an ordinary size, as a real server sends.
    let long = matches!(step.act, Act::Padded(..));
    let mut peer = Peer::configured(Profile {
        expired: matches!(step.act, Act::Expired),
        fragment: (!long).then_some(256),
        ..Profile::default()
    });
    // rustls holds 64 KiB by default and would cut the oversized bodies.
    peer.server.set_buffer_limit(None);
    let root = match step.act {
        Act::Certificate => Peer::new(false, true).root,
        _ => peer.root.clone(),
    };
    let mut memory = Memory {
        peer: Some(peer),
        stride: usize::MAX,
        response: step.act.response().unwrap_or_default(),
        ..Memory::default()
    };
    match step.act {
        Act::PrivateAnswer => memory.v6 = Ipv6Addr::LOCALHOST.octets().to_vec(),
        Act::OtherPeer => {
            // The stream reports the usual address, not this checked one.
            memory.v4 = Some([93, 184, 216, 35]);
            memory.fault = Fault::WrongPeer;
        }
        Act::Trickle => memory.stride = 1,
        _ => {}
    }
    let stop = memory.stop.clone();
    // A real server encrypts on its own machine. This one shares our thread
    // and seals a whole body inside one read, which must not use up the
    // second that a single wait may take. Every other cost still counts.
    let served = Cell::new(Duration::ZERO);
    let controls = Controls {
        resolver: "192.0.2.1:53".parse().unwrap(),
        ids,
        elapsed: &|| start.elapsed() - served.get(),
        cancelled: &stop,
    };
    let pause = Duration::from_millis(400);
    let outcome = if matches!(step.act, Act::Trickle) {
        let mut slow = Slow(&mut memory, pause);
        broker::drive_fixture(broker, work.ticket, controls, &mut slow, &root)
    } else {
        let mut peer = Served(&mut memory, &served);
        broker::drive_fixture(broker, work.ticket, controls, &mut peer, &root)
    };
    check(&memory, step, ids);
    outcome
}

/// The traffic of this hop alone. A failed assertion ends the process, which
/// the app reports as a lost service instead of the expected reason.
fn check(memory: &Memory, step: Step, ids: [u16; 2]) {
    assert_eq!(memory.resolver_calls, 1);
    assert_eq!(memory.questions, [1, 28]);
    assert_eq!(memory.query_ids, ids);
    let peer = match step.act {
        Act::PrivateAnswer => None,
        Act::OtherPeer => Some(([93, 184, 216, 35], 443)),
        _ => Some(PINNED),
    };
    let peers: Vec<_> = peer.map(SocketAddr::from).into_iter().collect();
    assert_eq!(memory.connections, peers);
    if step.act.response().is_some() {
        let start = format!("GET {} HTTP/1.1\r\nHost: fixture.test\r\n", step.target);
        let request = std::str::from_utf8(&memory.request).unwrap();
        assert_eq!(memory.server_name.as_deref(), Some("fixture.test"));
        assert!(request.starts_with(&start) && request.ends_with("Connection: close\r\n\r\n"));
        assert!(!request.contains("Cookie") && !request.contains("Referer"));
    } else {
        // INVARIANT: A peer that failed any check never receives a request.
        assert!(memory.request.is_empty());
    }
    if matches!(step.act, Act::PrivateAnswer | Act::OtherPeer) {
        assert_eq!(memory.writes, 0);
    }
}

/// Keeps the synthetic server's own work off the clock.
struct Served<'a, T>(T, &'a Cell<Duration>);

impl<T> Served<'_, T> {
    fn timed<R>(&mut self, act: impl FnOnce(&mut T) -> R) -> R {
        let begin = Instant::now();
        let result = act(&mut self.0);
        self.1.set(self.1.get() + begin.elapsed());
        result
    }
}

impl ControlledIo for Served<'_, &mut Memory> {
    fn udp(&mut self, resolver: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        Ok(Served(self.0.udp(resolver, wait)?, self.1))
    }

    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        Ok(Served(self.0.tcp(pinned, wait)?, self.1))
    }
}

impl<T: Channel> Channel for Served<'_, T> {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.0.peer_addr()
    }

    fn send(&mut self, bytes: &[u8], wait: Duration) -> io::Result<usize> {
        self.timed(|peer| peer.send(bytes, wait))
    }

    fn receive(&mut self, bytes: &mut [u8], wait: Duration) -> io::Result<(usize, SocketAddr)> {
        self.timed(|peer| peer.receive(bytes, wait))
    }
}

/// Real waiting between single bytes, below the limit of one wait.
struct Slow<'a>(&'a mut Memory, Duration);
struct SlowChannel<T>(T, Duration);

impl ControlledIo for Slow<'_> {
    fn udp(&mut self, resolver: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        self.0.udp(resolver, wait)
    }

    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        Ok(SlowChannel(self.0.tcp(pinned, wait)?, self.1))
    }
}

impl<T: Channel> Channel for SlowChannel<T> {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.0.peer_addr()
    }

    fn send(&mut self, bytes: &[u8], wait: Duration) -> io::Result<usize> {
        self.0.send(bytes, wait)
    }

    fn receive(&mut self, bytes: &mut [u8], wait: Duration) -> io::Result<(usize, SocketAddr)> {
        std::thread::sleep(self.1);
        self.0.receive(bytes, wait)
    }
}
