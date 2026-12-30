mod dns;
mod stream;
#[path = "../../../tls/tests/support/mod.rs"]
mod tls_peer;

use broker::{Channel, ControlledIo, Controls, Outcome};
use resources::Url;
use resources::broker::{Broker, BrokerError, Intent, Ticket};
use std::cell::Cell;
use std::io;
use std::net::SocketAddr;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
pub use tls_peer::Peer;
#[allow(
    unused_imports,
    reason = "Only the trial replies choose a record size."
)]
pub use tls_peer::Profile;

#[derive(Default, PartialEq)]
pub enum Fault {
    #[default]
    None,
    WrongResolver,
    WrongSource,
    WrongPeer,
    ShortDatagram,
    PacketSize(usize),
    WrongId,
    CancelDns,
    CancelConnect,
    CancelRead,
    CancelWrite,
    CancelAnswer,
    Delay(Duration),
    NoProgress,
    Truncate,
    Stall,
    StallTcp,
}

#[derive(Default)]
pub struct Memory {
    pub fault: Fault,
    pub now: Rc<Cell<Duration>>,
    pub stop: Arc<AtomicBool>,
    pub peer: Option<Peer>,
    pub resolver_calls: usize,
    pub questions: Vec<u16>,
    pub query_ids: Vec<u16>,
    pub v4: Option<[u8; 4]>,
    pub v6: Vec<u8>,
    pub connections: Vec<SocketAddr>,
    pub stride: usize,
    pub writes: usize,
    pub request: Vec<u8>,
    pub server_name: Option<String>,
    pub closed: bool,
    /// Passes while the first bytes after the request are on their way.
    pub answer_delay: Duration,
    pub response: Vec<u8>,
    pub stream_dropped: bool,
}

pub struct Run {
    pub broker: Broker,
    pub ticket: Ticket,
    pub io: Memory,
    pub root: Vec<u8>,
    pub ids: [u16; 2],
}

impl Run {
    pub fn new() -> Self {
        let mut broker = Broker::default();
        let url = Url::parse("https://fixture.test:8443/read?q=3#here").unwrap();
        broker.navigate(None, Intent::Controlled, url).unwrap();
        let peer = Peer::new(false, true);
        let root = peer.root.clone();
        let io = Memory {
            peer: Some(peer),
            stride: usize::MAX,
            response: b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\n\r\nok"
                .to_vec(),
            ..Memory::default()
        };
        Self {
            ticket: broker.dispatch().unwrap().ticket,
            broker,
            io,
            root,
            ids: [17, 93],
        }
    }

    pub fn drive(&mut self) -> Outcome {
        // The peer can move time or cancel during an operation without
        // sleeping or racing a second thread against the test.
        let now = self.io.now.clone();
        let stop = self.io.stop.clone();
        let controls = Controls {
            resolver: "192.0.2.1:53".parse().unwrap(),
            ids: self.ids,
            elapsed: &|| now.get(),
            cancelled: &stop,
        };
        broker::drive_fixture(
            &mut self.broker,
            self.ticket,
            controls,
            &mut self.io,
            &self.root,
        )
    }

    pub fn assert_retired(&self) {
        assert_eq!(
            self.broker.decoded_bytes(self.ticket.request().document()),
            Err(BrokerError::Stale)
        );
    }
}

impl ControlledIo for Memory {
    fn udp(&mut self, resolver: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        assert_eq!(resolver, "192.0.2.1:53".parse().unwrap());
        assert_eq!(wait, Duration::from_secs(1));
        self.resolver_calls += 1;
        Ok(dns::Resolver::new(self, resolver))
    }

    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        assert_eq!(wait, Duration::from_secs(1));
        self.connections.push(pinned);
        if self.fault == Fault::CancelConnect {
            self.stop.store(true, Ordering::Relaxed);
        }
        Ok(stream::Stream::new(self, pinned))
    }
}
