use crate::{Channel, ControlledIo};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, UdpSocket};
use std::time::Duration;

// INVARIANT: No variant means safe code cannot acquire socket authority,
// even in a test build. ADR 036 requires a separate isolation review.
enum Sockets {}

impl Sockets {
    fn local_address(resolver: SocketAddr) -> SocketAddr {
        match resolver {
            SocketAddr::V4(_) => SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)),
            SocketAddr::V6(_) => SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0)),
        }
    }
}

impl ControlledIo for Sockets {
    fn udp(&mut self, resolver: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        // A connected socket limits incoming packets to this resolver.
        // Keep the sender on each reply for the driver's independent check.
        let socket = UdpSocket::bind(Self::local_address(resolver))?;
        socket.set_write_timeout(Some(wait))?;
        socket.set_read_timeout(Some(wait))?;
        socket.connect(resolver)?;
        Ok(socket)
    }

    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        // Numeric addresses cannot trigger a second hostname lookup or
        // cause a failed connection to fall back to another answer.
        TcpStream::connect_timeout(&pinned, wait)
    }
}

impl Channel for UdpSocket {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        UdpSocket::peer_addr(self)
    }

    fn send(&mut self, bytes: &[u8], wait: Duration) -> io::Result<usize> {
        self.set_write_timeout(Some(wait))?;
        UdpSocket::send(self, bytes)
    }

    fn receive(&mut self, bytes: &mut [u8], wait: Duration) -> io::Result<(usize, SocketAddr)> {
        self.set_read_timeout(Some(wait))?;
        self.recv_from(bytes)
    }
}

impl Channel for TcpStream {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        TcpStream::peer_addr(self)
    }

    fn send(&mut self, bytes: &[u8], wait: Duration) -> io::Result<usize> {
        self.set_write_timeout(Some(wait))?;
        // A single write returns control for cancellation between fragments.
        self.write(bytes)
    }

    fn receive(&mut self, bytes: &mut [u8], wait: Duration) -> io::Result<(usize, SocketAddr)> {
        self.set_read_timeout(Some(wait))?;
        Ok((self.read(bytes)?, self.peer_addr()?))
    }
}

#[test]
fn resolver_binding_uses_an_ephemeral_port_in_the_same_family() {
    for (resolver, local) in [
        ("192.0.2.1:53", "0.0.0.0:0"),
        ("[2001:db8::1]:53", "[::]:0"),
    ] {
        assert_eq!(
            Sockets::local_address(resolver.parse().unwrap()),
            local.parse::<SocketAddr>().unwrap()
        );
    }
}
