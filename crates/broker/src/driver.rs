use crate::{Channel, ControlledIo, Controls, Error};
use resources::broker::{Broker, Completion, Failure, Ticket};
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::sync::atomic::Ordering;
use std::time::Duration;
use transport::Exchange;

// A stalled peer gets one bounded wait per call. The broker separately
// charges the full hop and queue time, including successful short reads.
const WAIT: Duration = Duration::from_secs(1);
const DNS_LIMIT: usize = 4096;

pub(super) struct Hop<'a> {
    pub broker: &'a mut Broker,
    pub ticket: Ticket,
    pub controls: Controls<'a>,
    pub other_timeouts: Vec<Failure>,
}

impl Hop<'_> {
    pub fn run(
        &mut self,
        io: &mut impl ControlledIo,
        trust: tls::Trust<'_>,
    ) -> Result<Completion, Error> {
        // Claim the exact ticket before ticking. A stale redirect shares
        // its successor's request ID and could otherwise consume its timeout.
        let [a, aaaa] = self.controls.ids;
        let queries = self.broker.questions(self.ticket, a, aaaa)?;
        // Release the broker borrow so clock ticks can retire both questions.
        let questions = [queries.a().to_vec(), queries.aaaa().to_vec()];
        let (a, aaaa) = self.resolve(io, questions)?;
        self.checkpoint()?;
        let (mut exchange, hello) = Exchange::from_dns(self.broker, self.ticket, &a, &aaaa, trust)?;

        // INVARIANT: Only the numeric pin selected from both answers can
        // receive TLS bytes. The broker retains the original DNS identity.
        let peer = exchange.peer();
        let mut stream = self.attempt(|wait| io.tcp(peer, wait))?;
        self.verify(&stream, peer)?;
        self.write(&mut stream, &hello)?;
        // Keep one fixed read buffer. Exchange owns all partial TLS records.
        let mut bytes = [0; 8192];
        loop {
            let n = self.read(&mut stream, peer, &mut bytes)?;
            if n == 0 {
                return Ok(exchange.eof(self.broker)?);
            }
            let outbound = exchange.feed(self.broker, &bytes[..n])?;
            self.write(&mut stream, &outbound)?;
        }
    }

    fn resolve(
        &mut self,
        io: &mut impl ControlledIo,
        [a, aaaa]: [Vec<u8>; 2],
    ) -> Result<(Vec<u8>, Vec<u8>), Error> {
        let resolver = self.controls.resolver;
        let mut channel = self.attempt(|wait| io.udp(resolver, wait))?;
        self.verify(&channel, resolver)?;
        let mut query = |bytes: &[u8]| {
            if self.attempt(|wait| channel.send(bytes, wait))? != bytes.len() {
                return Err(Error::DatagramSize);
            }
            // Read one byte past the parser ceiling so kernel truncation
            // cannot turn an oversized datagram into a valid 4 KiB reply.
            let mut reply = vec![0; DNS_LIMIT + 1];
            let n = self.read(&mut channel, resolver, &mut reply)?;
            if !(1..=DNS_LIMIT).contains(&n) {
                return Err(Error::DatagramSize);
            }
            reply.truncate(n);
            Ok(reply)
        };
        Ok((query(&a)?, query(&aaaa)?))
    }

    fn verify(&mut self, channel: &impl Channel, peer: SocketAddr) -> Result<(), Error> {
        if self.attempt(|_| channel.peer_addr())? != peer {
            return Err(Error::PeerMismatch);
        }
        Ok(())
    }

    fn read(
        &mut self,
        channel: &mut impl Channel,
        peer: SocketAddr,
        bytes: &mut [u8],
    ) -> Result<usize, Error> {
        let (n, source) = self.attempt(|wait| channel.receive(bytes, wait))?;
        if source != peer {
            return Err(Error::PeerMismatch);
        }
        if n > bytes.len() {
            return Err(Error::Io(ErrorKind::InvalidData));
        }
        Ok(n)
    }

    fn write(&mut self, stream: &mut impl Channel, mut bytes: &[u8]) -> Result<(), Error> {
        while !bytes.is_empty() {
            let n = self.attempt(|wait| stream.send(bytes, wait))?;
            if n == 0 {
                return Err(Error::Io(ErrorKind::WriteZero));
            }
            bytes = bytes.get(n..).ok_or(Error::Io(ErrorKind::InvalidData))?;
        }
        Ok(())
    }

    fn attempt<T>(
        &mut self,
        operation: impl FnOnce(Duration) -> io::Result<T>,
    ) -> Result<T, Error> {
        let start = self.checkpoint()?;
        let result = operation(WAIT);
        // Even a successful read arriving late cannot unlock a GET or
        // publish a response. Discard platform diagnostics with peer data.
        if self.checkpoint()? - start > WAIT {
            return Err(Error::Io(ErrorKind::TimedOut));
        }
        result.map_err(|err| Error::Io(err.kind()))
    }

    fn checkpoint(&mut self) -> Result<Duration, Error> {
        let now = (self.controls.elapsed)();
        let mut timeout = None;
        // Advancing a shared broker can expire siblings. Deliver their
        // failures exactly once, separately from this ticket's outcome.
        for failure in self.broker.advance(now)? {
            if failure.request == self.ticket.request() {
                timeout = Some(failure.error);
            } else {
                self.other_timeouts.push(failure);
            }
        }
        if let Some(error) = timeout {
            return Err(Error::Broker(error));
        }
        if self.controls.cancelled.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        Ok(now)
    }
}
