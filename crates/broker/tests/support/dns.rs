use super::{Channel, Duration, Fault, Memory, Ordering, SocketAddr, io};

pub struct Resolver<'a> {
    memory: &'a mut Memory,
    address: SocketAddr,
    packet: Vec<u8>,
}

impl<'a> Resolver<'a> {
    pub fn new(memory: &'a mut Memory, address: SocketAddr) -> Self {
        Self {
            memory,
            address,
            packet: vec![],
        }
    }
}

impl Channel for Resolver<'_> {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        if self.memory.fault == Fault::WrongResolver {
            return Ok("192.0.2.1:54".parse().unwrap());
        }
        Ok(self.address)
    }

    fn send(&mut self, bytes: &[u8], wait: Duration) -> io::Result<usize> {
        assert_eq!(wait, Duration::from_secs(1));
        assert!(self.packet.is_empty());
        let kind = u16::from_be_bytes(bytes[bytes.len() - 4..bytes.len() - 2].try_into().unwrap());
        self.memory.questions.push(kind);
        self.memory
            .query_ids
            .push(u16::from_be_bytes([bytes[0], bytes[1]]));
        let address: &[u8] = match kind {
            1 => self.memory.v4.as_ref().unwrap_or(&[93, 184, 216, 34]),
            28 => &self.memory.v6,
            _ => panic!("Unexpected query"),
        };
        self.packet.extend(bytes);
        self.packet[2..4].copy_from_slice(&[0x81, 0x80]);
        if !address.is_empty() {
            self.packet[7] = 1;
            self.packet.extend([0xc0, 12]);
            self.packet.extend(&bytes[bytes.len() - 4..]);
            self.packet.extend([0, 0, 0, 30, 0, address.len() as u8]);
            self.packet.extend(address);
        }
        if self.memory.fault == Fault::ShortDatagram {
            return Ok(bytes.len() - 1);
        }
        Ok(bytes.len())
    }

    fn receive(&mut self, bytes: &mut [u8], wait: Duration) -> io::Result<(usize, SocketAddr)> {
        assert_eq!(wait, Duration::from_secs(1));
        let mut source = self.address;
        match self.memory.fault {
            Fault::WrongSource => source.set_port(54),
            Fault::WrongId => self.packet[0] ^= 1,
            Fault::PacketSize(n) => self.packet.resize(n, 0),
            Fault::CancelDns => self.memory.stop.store(true, Ordering::Relaxed),
            Fault::Delay(delay) => self.memory.now.set(self.memory.now.get() + delay),
            Fault::Stall => return Err(io::ErrorKind::TimedOut.into()),
            _ => {}
        }
        let n = bytes.len().min(self.packet.len());
        bytes[..n].copy_from_slice(&self.packet[..n]);
        self.packet.clear();
        Ok((n, source))
    }
}
