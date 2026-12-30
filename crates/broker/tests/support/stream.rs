use super::{Channel, Duration, Fault, Memory, Ordering, Peer, SocketAddr, io};
use std::collections::VecDeque;
use std::io::{Read, Write};

pub struct Stream<'a> {
    memory: &'a mut Memory,
    address: SocketAddr,
    peer: Peer,
    pending: VecDeque<u8>,
}

impl<'a> Stream<'a> {
    pub fn new(memory: &'a mut Memory, address: SocketAddr) -> Self {
        Self {
            address,
            peer: memory.peer.take().unwrap(),
            memory,
            pending: VecDeque::new(),
        }
    }

    fn process_application(&mut self) {
        let server = &mut self.peer.server;
        self.memory.server_name = server.server_name().map(str::to_owned);
        if server.is_handshaking() {
            return;
        }
        let mut bytes = [0; 1024];
        match server.reader().read(&mut bytes) {
            Ok(0) => self.memory.closed = true,
            Ok(n) => {
                assert!(self.memory.request.is_empty());
                self.memory.request.extend(&bytes[..n]);
                server.writer().write_all(&self.memory.response).unwrap();
                if self.memory.fault != Fault::Truncate {
                    server.send_close_notify();
                }
            }
            Err(e) => assert_eq!(e.kind(), io::ErrorKind::WouldBlock),
        }
    }
}

impl Drop for Stream<'_> {
    fn drop(&mut self) {
        self.memory.stream_dropped = true;
    }
}

impl Channel for Stream<'_> {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        if self.memory.fault == Fault::WrongPeer {
            return Ok("93.184.216.34:443".parse().unwrap());
        }
        Ok(self.address)
    }

    fn send(&mut self, bytes: &[u8], wait: Duration) -> io::Result<usize> {
        assert_eq!(wait, Duration::from_secs(1));
        self.memory.writes += 1;
        let n = bytes.len().min(self.memory.stride);
        match self.memory.fault {
            Fault::NoProgress => return Ok(0),
            Fault::CancelWrite => self.memory.stop.store(true, Ordering::Relaxed),
            _ => {}
        }
        self.peer.deliver(&bytes[..n]);
        self.process_application();
        Ok(n)
    }

    fn receive(&mut self, bytes: &mut [u8], wait: Duration) -> io::Result<(usize, SocketAddr)> {
        assert_eq!(wait, Duration::from_secs(1));
        if self.memory.fault == Fault::StallTcp {
            return Err(io::ErrorKind::TimedOut.into());
        }
        if self.pending.is_empty() {
            self.pending
                .extend(self.peer.outgoing().into_iter().flatten());
        }
        let n = bytes.len().min(self.memory.stride);
        let count = self.pending.read(&mut bytes[..n])?;
        if !self.memory.request.is_empty() {
            let delay = std::mem::take(&mut self.memory.answer_delay);
            self.memory.now.set(self.memory.now.get() + delay);
        }
        if self.memory.fault == Fault::CancelRead
            || (self.memory.fault == Fault::CancelAnswer && !self.memory.request.is_empty())
        {
            self.memory.stop.store(true, Ordering::Relaxed);
        }
        Ok((count, self.address))
    }
}
