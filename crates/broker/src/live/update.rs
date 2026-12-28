//! A maintenance worker has a fixed file identity and no document channel.
use super::{Channel, PublicIo};
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tls::{Error, SecurityFile};
use transport::Update;

#[cfg(test)]
mod tests;

struct Deadline<'a> {
    until: Instant,
    stopped: &'a dyn Fn() -> bool,
}

impl Deadline<'_> {
    fn left(&self) -> Result<Duration, Error> {
        if (self.stopped)() {
            return Err(Error::Closed);
        }
        self.until
            .checked_duration_since(Instant::now())
            .filter(|duration| !duration.is_zero())
            .ok_or(Error::Closed)
    }

    fn send(
        &self,
        stream: &mut impl Channel,
        peer: SocketAddr,
        mut bytes: &[u8],
    ) -> Result<(), Error> {
        while !bytes.is_empty() {
            // Retain the numeric pin across short writes, including the
            // first application byte after the handshake completes.
            if stream.peer_addr().map_err(|_| Error::Closed)? != peer {
                return Err(Error::Name);
            }
            let sent = stream
                .send(bytes, self.left()?)
                .map_err(|_| Error::Closed)?;
            if sent == 0 {
                return Err(Error::Closed);
            }
            bytes = bytes.get(sent..).ok_or(Error::Length)?;
        }
        self.left()?;
        Ok(())
    }

    fn transfer(
        &self,
        mut stream: impl Channel,
        mut update: Update,
        hello: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let peer = update.peer();
        self.send(&mut stream, peer, hello)?;
        let mut input = [0u8; 8192];
        loop {
            let (n, source) = stream
                .receive(&mut input, self.left()?)
                .map_err(|_| Error::Closed)?;
            self.left()?;
            if source != peer {
                return Err(Error::Name);
            }
            if n == 0 {
                let body = update.eof()?;
                self.left()?;
                return Ok(body);
            }
            let reply = update.feed(input.get(..n).ok_or(Error::Length)?)?;
            self.send(&mut stream, peer, &reply)?;
        }
    }
}

pub(super) fn fetch(
    file: SecurityFile,
    roots: &[u8],
    stopped: &dyn Fn() -> bool,
    io: &mut impl PublicIo,
) -> Result<Vec<u8>, Error> {
    // One absolute deadline includes both address families and all records.
    // Never retry one family, the GET or a failed connection.
    let time = Deadline {
        until: Instant::now() + Duration::from_secs(10),
        stopped,
    };
    time.left()?;
    let (update, hello) = Update::start(file, roots, |host| {
        io.resolve(host, time.left()?).map_err(|_| Error::Name)
    })?;
    let stream = io
        .tcp(update.peer(), time.left()?)
        .map_err(|_| Error::Closed)?;
    time.transfer(stream, update, &hello)
}
