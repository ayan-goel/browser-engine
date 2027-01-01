use crate::{Channel, ControlledIo, Error};
use resources::broker::{Broker, BrokerError, Completion, Failure, Ticket};
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use transport::{Exchange, Idle};

// A stalled peer gets one bounded wait per call. The broker separately
// charges the full hop and queue time, including successful short reads.
pub(super) const WAIT: Duration = Duration::from_secs(1);
const DNS_LIMIT: usize = 4096;

/// How a hop reaches the scheduler: its own, or one that hops share.
pub(crate) trait Books {
    fn with<T>(&mut self, act: impl FnOnce(&mut Broker) -> T) -> T;

    /// Tick the clock and report every request that ran out of time. Read the
    /// clock inside, so that two hops cannot report their times out of order.
    fn advance(
        &mut self,
        elapsed: &dyn Fn() -> Duration,
    ) -> Result<(Duration, Vec<Failure>), BrokerError> {
        self.with(|broker| {
            let now = elapsed();
            Ok((now, broker.advance(now)?))
        })
    }
}

impl Books for &mut Broker {
    fn with<T>(&mut self, act: impl FnOnce(&mut Broker) -> T) -> T {
        act(self)
    }
}

pub(super) struct Hop<'a, B> {
    pub broker: B,
    pub ticket: Ticket,
    pub elapsed: &'a dyn Fn() -> Duration,
    pub cancelled: &'a AtomicBool,
    /// The longest single wait, asked again before every operation.
    pub wait: fn(&Broker, Ticket) -> Result<Duration, BrokerError>,
    pub other_timeouts: Vec<Failure>,
}

impl<B: Books> Hop<'_, B> {
    pub fn run(
        &mut self,
        resolver: SocketAddr,
        [a, aaaa]: [u16; 2],
        io: &mut impl ControlledIo,
        trust: tls::Trust<'_>,
    ) -> Result<Completion, Error> {
        // Claim the exact ticket before ticking. A stale redirect shares
        // its successor's request ID and could otherwise consume its timeout.
        // Release the broker borrow so clock ticks can retire both questions.
        let ticket = self.ticket;
        let questions = self.broker.with(|broker| {
            let queries = broker.questions(ticket, a, aaaa)?;
            Ok::<_, BrokerError>([queries.a().to_vec(), queries.aaaa().to_vec()])
        })?;
        let (a, aaaa) = self.resolve(io, resolver, questions)?;
        self.checkpoint()?;
        let (exchange, hello) = self
            .broker
            .with(|broker| Exchange::from_dns(broker, ticket, &a, &aaaa, trust))?;
        let peer = exchange.peer();
        let stream = self.attempt(|wait| io.tcp(peer, wait))?;
        self.transfer(stream, exchange, &hello)
    }

    pub fn transfer(
        &mut self,
        stream: impl Channel,
        exchange: Exchange,
        hello: &[u8],
    ) -> Result<Completion, Error> {
        Ok(self.converse(stream, exchange, hello)?.0)
    }

    /// Transfer one response. A connection that can go on comes back with
    /// the number its adapter gave it.
    pub fn converse(
        &mut self,
        stream: impl Channel,
        mut exchange: Exchange,
        opening: &[u8],
    ) -> Result<(Completion, Option<(Idle, u64)>), Error> {
        let result = self.exchange(stream, &mut exchange, opening);
        match result {
            // The server closed a kept connection. The driver may ask again,
            // but never after a stop or a deadline.
            Err(Error::Io(kind))
                if exchange.unanswered()
                    && !matches!(kind, ErrorKind::TimedOut | ErrorKind::Interrupted) =>
            {
                Err(Error::Exchange(transport::Error::Stale))
            }
            Err(error) => Err(error),
            Ok(kept) => Ok((self.broker.with(|broker| exchange.eof(broker))?, kept)),
        }
    }

    fn exchange(
        &mut self,
        mut stream: impl Channel,
        exchange: &mut Exchange,
        hello: &[u8],
    ) -> Result<Option<(Idle, u64)>, Error> {
        // INVARIANT: Only the numeric pin selected from both answers can
        // receive TLS bytes. The broker retains the original DNS identity.
        let peer = exchange.peer();
        self.verify(&stream, peer)?;
        self.write(&mut stream, hello)?;
        // Keep one fixed read buffer. Exchange owns all partial TLS records.
        let mut bytes = [0; 8192];
        loop {
            let n = self.read(&mut stream, peer, &mut bytes)?;
            if n == 0 {
                if exchange.unanswered() {
                    return Err(Error::Exchange(transport::Error::Stale));
                }
                return Ok(None);
            }
            let outbound = self
                .broker
                .with(|broker| exchange.feed(broker, &bytes[..n]))?;
            if exchange.ended() {
                // The peer may already be gone. Failing to say goodbye must
                // not discard a message that arrived whole.
                let _ = self.write(&mut stream, &outbound);
                // A stop or a deadline still counts after the last byte.
                self.checkpoint()?;
                let idle = exchange.rest();
                return Ok(idle.and_then(|idle| Some((idle, stream.park()?))));
            }
            self.write(&mut stream, &outbound)?;
        }
    }

    fn resolve(
        &mut self,
        io: &mut impl ControlledIo,
        resolver: SocketAddr,
        [a, aaaa]: [Vec<u8>; 2],
    ) -> Result<(Vec<u8>, Vec<u8>), Error> {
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

    pub fn attempt<T>(
        &mut self,
        operation: impl FnOnce(Duration) -> io::Result<T>,
    ) -> Result<T, Error> {
        let start = self.checkpoint()?;
        let (wait, ticket) = (self.wait, self.ticket);
        let wait = self.broker.with(|broker| wait(broker, ticket))?;
        let result = operation(wait);
        // Even a successful read arriving late cannot unlock a GET or
        // publish a response. Discard platform diagnostics with peer data.
        if self.checkpoint()? - start > wait {
            return Err(Error::Io(ErrorKind::TimedOut));
        }
        result.map_err(|err| Error::Io(err.kind()))
    }

    fn checkpoint(&mut self) -> Result<Duration, Error> {
        let (now, failures) = self.broker.advance(self.elapsed)?;
        let mut timeout = None;
        // Advancing a shared broker can expire siblings. Deliver their
        // failures exactly once, separately from this ticket's outcome.
        for failure in failures {
            if failure.request == self.ticket.request() {
                timeout = Some(failure.error);
            } else {
                self.other_timeouts.push(failure);
            }
        }
        if let Some(error) = timeout {
            return Err(Error::Broker(error));
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        Ok(now)
    }
}
