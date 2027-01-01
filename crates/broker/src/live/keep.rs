//! What the transfers of one page share: their sockets and the connections
//! that wait for the next request.
use super::{Idle, PublicIo, lookup};
use crate::Channel;
use crate::sockets::{Sockets, Stop};
use resources::Origin;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::time::Duration;

/// No connection. This type has no value, so nothing can use it as one.
pub(crate) enum Closed {}

impl Channel for Closed {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        match *self {}
    }
    fn send(&mut self, _: &[u8], _: Duration) -> io::Result<usize> {
        match *self {}
    }
    fn receive(&mut self, _: &mut [u8], _: Duration) -> io::Result<(usize, SocketAddr)> {
        match *self {}
    }
}

/// Connections that this page's child keeps between its requests. They end
/// with the child, so no page, tab or later visit can share one.
#[derive(Default)]
pub(crate) struct Kept(Mutex<Vec<(Idle, u64)>>);

impl Kept {
    /// Take one out for this origin. Nobody else can have it until it is
    /// put back after a complete answer.
    pub fn take(&self, origin: &Origin) -> Option<(Idle, u64)> {
        let all = &mut *self.0.lock().unwrap();
        let at = all.iter().position(|(idle, _)| idle.serves(origin))?;
        Some(all.remove(at))
    }

    pub fn put(&self, next: Option<(Idle, u64)>) {
        self.0.lock().unwrap().extend(next);
    }
}

impl PublicIo for Sockets<'_> {
    fn resolve(&mut self, host: &str, wait: Duration) -> io::Result<Vec<IpAddr>> {
        lookup::system(host, wait, self.stopped())
    }

    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        self.connect(pinned, wait)
    }

    fn reopen(&mut self, id: u64) -> io::Result<impl Channel + '_> {
        Sockets::reopen(self, id)
    }
}

/// Sockets that several transfers of one page may use at once.
pub(crate) trait Lend: Sync {
    type Io<'s>: PublicIo
    where
        Self: 's;

    /// For one transfer, which ends when `stopped` says so.
    fn lend<'s>(&'s self, stopped: &'s Stop<'s>) -> Self::Io<'s>;
}

impl Lend for Sockets<'_> {
    type Io<'s>
        = Sockets<'s>
    where
        Self: 's;

    fn lend<'s>(&'s self, stopped: &'s Stop<'s>) -> Sockets<'s> {
        self.share(stopped)
    }
}
