//! One loopback listener standing in for a public server.
use super::tls_peer::Peer;
use super::{Authority, Channel, Duration, IpAddr, PUBLIC_PIN, PublicIo, SocketAddr, Sockets};
use super::{Lend, Stop};
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::sync::Mutex;
use std::thread;

const REPLY: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\n\r\nok";

/// Supplies answers and dials one local listener in place of the public pin.
pub struct Local<'a> {
    pub sockets: Sockets<'a>,
    pub listener: SocketAddr,
    pub answers: Vec<IpAddr>,
    pub lookups: Vec<String>,
    pub pins: Vec<SocketAddr>,
    /// Report the pin as the peer. Otherwise the kernel's answer stands.
    pub posing: bool,
    pub seen: Option<&'a Mutex<Seen>>,
}

/// What every transfer of one child asked for.
#[derive(Default)]
pub struct Seen {
    pub lookups: Vec<String>,
    pub pins: Vec<SocketAddr>,
}

/// The same listener for a child that runs several transfers at once.
pub struct Lent<'a> {
    pub sockets: Sockets<'a>,
    pub listener: SocketAddr,
    pub answers: Vec<IpAddr>,
    pub seen: Mutex<Seen>,
}

impl Lend for Lent<'_> {
    type Io<'s>
        = Local<'s>
    where
        Self: 's;

    fn lend<'s>(&'s self, stopped: &'s Stop<'s>) -> Local<'s> {
        Local {
            sockets: self.sockets.share(stopped),
            listener: self.listener,
            answers: self.answers.clone(),
            lookups: vec![],
            pins: vec![],
            posing: true,
            seen: Some(&self.seen),
        }
    }
}

struct Posing<C>(C, Option<SocketAddr>);

impl<C: Channel> Channel for Posing<C> {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.1.map_or_else(|| self.0.peer_addr(), Ok)
    }

    fn send(&mut self, bytes: &[u8], wait: Duration) -> io::Result<usize> {
        self.0.send(bytes, wait)
    }

    fn receive(&mut self, bytes: &mut [u8], wait: Duration) -> io::Result<(usize, SocketAddr)> {
        let (n, peer) = self.0.receive(bytes, wait)?;
        Ok((n, self.1.unwrap_or(peer)))
    }

    fn park(self) -> Option<u64> {
        self.0.park()
    }
}

impl PublicIo for Local<'_> {
    fn resolve(&mut self, host: &str, _wait: Duration) -> io::Result<Vec<IpAddr>> {
        self.lookups.push(host.into());
        if let Some(seen) = self.seen {
            seen.lock().unwrap().lookups.push(host.into());
        }
        Ok(self.answers.clone())
    }

    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        self.pins.push(pinned);
        if let Some(seen) = self.seen {
            seen.lock().unwrap().pins.push(pinned);
        }
        let stream = self.sockets.connect(self.listener, wait)?;
        Ok(Posing(stream, self.posing.then_some(pinned)))
    }

    fn reopen(&mut self, id: u64) -> io::Result<impl Channel + '_> {
        let stream = self.sockets.reopen(id)?;
        let pinned = self
            .posing
            .then(|| SocketAddr::new(PUBLIC_PIN.parse().unwrap(), 443));
        Ok(Posing(stream, pinned))
    }
}

pub fn local<'a>(listener: &TcpListener, stopped: &'a (dyn Fn() -> bool + Sync)) -> Local<'a> {
    Local {
        sockets: Sockets::new(Authority::loopback(), stopped),
        listener: listener.local_addr().unwrap(),
        answers: vec![PUBLIC_PIN.parse().unwrap()],
        lookups: vec![],
        pins: vec![],
        posing: true,
        seen: None,
    }
}

pub fn lent<'a>(listener: &TcpListener, stopped: &'a (dyn Fn() -> bool + Sync)) -> Lent<'a> {
    Lent {
        sockets: Sockets::new(Authority::loopback(), stopped),
        listener: listener.local_addr().unwrap(),
        answers: vec![PUBLIC_PIN.parse().unwrap()],
        seen: Mutex::default(),
    }
}

/// Answer one connection and return the plaintext the client sent.
pub fn answer(listener: TcpListener, peer: Peer) -> thread::JoinHandle<Vec<u8>> {
    answer_with(listener, peer, REPLY)
}

pub fn answer_with(
    listener: TcpListener,
    mut peer: Peer,
    reply: &'static [u8],
) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut bytes = [0; 4096];
        loop {
            let n = socket.read(&mut bytes).unwrap_or(0);
            // A refused certificate closes the socket without a TLS alert.
            if n == 0 {
                return request;
            }
            peer.deliver(&bytes[..n]);
            if !peer.server.is_handshaking() && request.is_empty() {
                let mut plain = [0; 4096];
                if let Ok(n) = peer.server.reader().read(&mut plain) {
                    request.extend(&plain[..n]);
                    peer.server.writer().write_all(reply).unwrap();
                    peer.server.send_close_notify();
                }
            }
            // A client that refuses this certificate resets the connection.
            // Report what it had sent rather than failing on the write.
            for record in peer.outgoing() {
                if socket.write_all(&record).is_err() {
                    return request;
                }
            }
            if !request.is_empty() {
                let _ = socket.shutdown(std::net::Shutdown::Write);
            }
        }
    })
}
