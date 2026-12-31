use std::io;
use std::net::SocketAddr;
use std::time::Duration;

/// Inject only in-memory peers. Each open returns one exclusive connected
/// channel that closes on drop. A channel cannot change its destination.
pub trait ControlledIo {
    fn udp(&mut self, resolver: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_>;
    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_>;
}

/// Each operation must return within the supplied wait. For UDP, preserve
/// datagram boundaries and the sender. For TCP, report the connected peer
/// and reserve a zero-byte receive for EOF. Never retry a failed transfer.
pub trait Channel {
    fn peer_addr(&self) -> io::Result<SocketAddr>;
    fn send(&mut self, bytes: &[u8], wait: Duration) -> io::Result<usize>;
    fn receive(&mut self, bytes: &mut [u8], wait: Duration) -> io::Result<(usize, SocketAddr)>;

    /// Leave the connection open with its adapter, which names it. Adapters
    /// that keep nothing close it.
    fn park(self) -> Option<u64>
    where
        Self: Sized,
    {
        None
    }
}
