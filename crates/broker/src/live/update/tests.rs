use super::*;
use std::io;
use std::net::IpAddr;

struct Memory {
    peer: SocketAddr,
    sent: Vec<u8>,
    names: Vec<String>,
    connections: usize,
}

impl Memory {
    fn new() -> Self {
        Self {
            peer: "93.184.216.34:443".parse().unwrap(),
            sent: vec![],
            names: vec![],
            connections: 0,
        }
    }
}

impl Channel for &mut Memory {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        Ok(self.peer)
    }
    fn send(&mut self, bytes: &[u8], _: Duration) -> io::Result<usize> {
        self.sent.push(bytes[0]);
        Ok(1)
    }
    fn receive(&mut self, _: &mut [u8], _: Duration) -> io::Result<(usize, SocketAddr)> {
        panic!("no read expected")
    }
}

impl PublicIo for Memory {
    fn resolve(&mut self, host: &str, _: Duration) -> io::Result<Vec<IpAddr>> {
        self.names.push(host.to_owned());
        Ok(vec![self.peer.ip(), "::1".parse().unwrap()])
    }
    fn tcp(&mut self, _: SocketAddr, _: Duration) -> io::Result<impl Channel + '_> {
        self.connections += 1;
        Err::<&mut Memory, _>(io::ErrorKind::PermissionDenied.into())
    }
}

#[test]
fn pin_and_stop_cover_every_write() {
    let mut io = Memory::new();
    let peer = io.peer;
    let other = "93.184.216.35:443".parse().unwrap();
    let time = Deadline {
        until: Instant::now() + Duration::from_secs(5),
        stopped: &|| false,
    };
    assert_eq!(time.send(&mut &mut io, other, b"x"), Err(Error::Name));
    let calls = std::cell::Cell::new(0);
    let stop = || {
        calls.set(calls.get() + 1);
        calls.get() > 1
    };
    let time = Deadline {
        stopped: &stop,
        ..time
    };
    assert_eq!(time.send(&mut &mut io, peer, b"abc"), Err(Error::Closed));
    assert_eq!(io.sent, b"a");
}

#[test]
fn unknown_file_or_stop_has_no_lookup() {
    let mut io = Memory::new();
    assert!(fetch(SecurityFile::Logs, &[], &|| true, &mut io).is_err());
    assert!(fetch(SecurityFile::Revocations([0; 32]), &[], &|| false, &mut io).is_err());
    assert!(fetch(SecurityFile::Logs, &[], &|| false, &mut io).is_err());
    assert!(io.names.is_empty() && io.connections == 0);
}
