//! The outbound TCP adapter. It has no UDP path, so a raw DNS packet cannot
//! leave this process beside the system resolver.
use crate::Channel;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[allow(unsafe_code)]
mod connect;
#[allow(unsafe_code)]
pub(crate) mod poll;
#[cfg(test)]
mod tests;

use poll::Interest;

/// Permission to open sockets, owned by one entry point and moved into one
/// adapter. It cannot be cloned, defaulted or rebuilt from a message.
pub(crate) struct Authority(Reach);

#[derive(Clone, Copy)]
enum Reach {
    Public,
    #[cfg(test)]
    Loopback,
}

impl Authority {
    /// The first caller in a process receives the authority. Later callers
    /// get nothing, so no second path can start opening sockets.
    pub fn claim() -> Option<Self> {
        static CLAIMED: AtomicBool = AtomicBool::new(false);
        (!CLAIMED.swap(true, Ordering::Relaxed)).then_some(Self(Reach::Public))
    }

    /// Unit tests reach their own listeners and nothing else. A mistake in
    /// a test therefore fails locally instead of producing traffic.
    #[cfg(test)]
    pub fn loopback() -> Self {
        Self(Reach::Loopback)
    }

    fn permits(&self, peer: SocketAddr) -> bool {
        match self.0 {
            // INVARIANT: Repeat the address policy beside the system call.
            // A driver defect alone must not reach a private address.
            Reach::Public => resources::permits_peer(peer.ip()),
            #[cfg(test)]
            Reach::Loopback => peer.ip().is_loopback(),
        }
    }
}

/// `stopped` is polled between bounded waits, so a stalled peer cannot delay
/// a stop by more than one slice.
pub(crate) struct Sockets<'a> {
    authority: Arc<Authority>,
    stopped: &'a Stop<'a>,
    parked: Arc<Mutex<Parked>>,
}

/// Several hops of one page may ask at once, each on a thread of its own.
pub(crate) type Stop<'a> = dyn Fn() -> bool + Sync + 'a;

/// Open connections between two requests. A number is never used twice.
#[derive(Default)]
struct Parked {
    last: u64,
    sockets: Vec<(u64, TcpStream, SocketAddr)>,
}

/// More sites than this on one page close their oldest connection.
const PARKED: usize = 6;

impl<'a> Sockets<'a> {
    pub fn new(authority: Authority, stopped: &'a Stop<'a>) -> Self {
        Self {
            authority: Arc::new(authority),
            stopped,
            parked: Arc::default(),
        }
    }

    /// The same authority and the same kept connections for another thread of
    /// this child, which may have a reason of its own to stop.
    pub fn share<'b>(&self, stopped: &'b Stop<'b>) -> Sockets<'b> {
        Sockets {
            authority: self.authority.clone(),
            stopped,
            parked: self.parked.clone(),
        }
    }

    pub fn stopped(&self) -> &'a Stop<'a> {
        self.stopped
    }

    /// One attempt at one numeric peer. No name, retry or second address.
    pub fn connect(&mut self, peer: SocketAddr, wait: Duration) -> io::Result<Stream<'a>> {
        if !self.authority.permits(peer) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        let socket = connect::start(peer)?;
        // Dropping the socket on any early return abandons the handshake.
        poll::wait(&socket, Interest::Write, wait, self.stopped)?;
        if let Some(error) = socket.take_error()? {
            return Err(error);
        }
        // Ask the kernel who answered. The driver compares it with the pin.
        let peer = socket.peer_addr()?;
        Ok(Stream {
            socket,
            peer,
            stopped: self.stopped,
            parked: self.parked.clone(),
        })
    }

    /// Take back a parked connection. It opened under the authority and
    /// still leads to the peer that the kernel named then.
    pub fn reopen(&mut self, id: u64) -> io::Result<Stream<'a>> {
        let sockets = &mut self.parked.lock().unwrap().sockets;
        let at = sockets.iter().position(|entry| entry.0 == id);
        let (_, socket, peer) = sockets.remove(at.ok_or(ErrorKind::NotConnected)?);
        Ok(Stream {
            socket,
            peer,
            stopped: self.stopped,
            parked: self.parked.clone(),
        })
    }
}

pub(crate) struct Stream<'a> {
    socket: TcpStream,
    peer: SocketAddr,
    stopped: &'a Stop<'a>,
    parked: Arc<Mutex<Parked>>,
}

impl Stream<'_> {
    fn transfer(
        &mut self,
        interest: Interest,
        wait: Duration,
        mut attempt: impl FnMut(&mut TcpStream) -> io::Result<usize>,
    ) -> io::Result<usize> {
        let start = std::time::Instant::now();
        loop {
            match attempt(&mut self.socket) {
                // Nothing moved, so waiting again repeats no transfer.
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {
                    let left = wait.saturating_sub(start.elapsed());
                    poll::wait(&self.socket, interest, left, self.stopped)?;
                }
                result => return result,
            }
        }
    }
}

impl Channel for Stream<'_> {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        Ok(self.peer)
    }

    fn send(&mut self, bytes: &[u8], wait: Duration) -> io::Result<usize> {
        // A single write returns control for cancellation between fragments.
        self.transfer(Interest::Write, wait, |socket| socket.write(bytes))
    }

    fn receive(&mut self, bytes: &mut [u8], wait: Duration) -> io::Result<(usize, SocketAddr)> {
        let n = self.transfer(Interest::Read, wait, |socket| socket.read(bytes))?;
        // A TCP stream has one sender. The driver checked it before writing,
        // and Darwin can no longer name it once the peer has closed.
        Ok((n, self.peer))
    }

    fn park(self) -> Option<u64> {
        let parked = &mut *self.parked.lock().unwrap();
        parked.last += 1;
        if parked.sockets.len() == PARKED {
            parked.sockets.remove(0);
        }
        parked.sockets.push((parked.last, self.socket, self.peer));
        Some(parked.last)
    }
}
