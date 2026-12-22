use crate::{Error, Result, record::Traffic, tickets::Tickets};

/// Authenticated byte records only. The caller enforces HTTP policy, byte
/// limits and deadlines. Drop the session to cancel without retrying.
pub struct Session(Option<Directions>);

struct Directions {
    tickets: Tickets,
    read: Option<Traffic>,
    write: Option<Traffic>,
}

impl Session {
    pub(crate) fn new(read: Traffic, write: Traffic) -> Self {
        Self(Some(Directions {
            tickets: Tickets::default(),
            read: Some(read),
            write: Some(write),
        }))
    }

    fn step<T>(&mut self, action: impl FnOnce(&mut Directions) -> Result<T>) -> Result<T> {
        // INVARIANT: No error permits further traffic, even in the opposite
        // direction. Normal close_notify retires just the sending direction.
        let mut keys = self.0.take().ok_or(Error::Closed)?;
        let result = action(&mut keys)?;
        self.0 = Some(keys);
        Ok(result)
    }

    /// Protect one application fragment of at most 16,384 bytes.
    pub fn send(&mut self, bytes: &[u8]) -> Result<Vec<u8>> {
        self.step(|keys| {
            // After peer closure this profile permits only our close response.
            if keys.read.is_none() {
                return Err(Error::Closed);
            }
            keys.write.as_mut().ok_or(Error::Closed)?.seal(23, bytes)
        })
    }

    /// Empty output covers both empty data and ticket processing. Only an
    /// authenticated close_notify ends the stream. No ticket bytes reach HTTP.
    pub fn receive(&mut self, record: &[u8]) -> Result<Option<Vec<u8>>> {
        self.step(|keys| {
            let reader = keys.read.as_mut().ok_or(Error::Closed)?;
            match reader.open(record)? {
                (22, fragment) => {
                    keys.tickets.push(&fragment)?;
                    Ok(Some(Vec::new()))
                }
                // A fragmented handshake cannot be interleaved with data
                // or silently abandoned at a clean shutdown (RFC 8446 §5.1).
                _ if keys.tickets.incomplete() => Err(Error::Unexpected),
                (23, bytes) => Ok(Some(bytes)),
                (21, alert) if alert == [1, 0] => {
                    keys.read = None;
                    Ok(None)
                }
                _ => Err(Error::Unexpected),
            }
        })
    }

    /// Emit close_notify once. The peer can still finish its response.
    pub fn close(&mut self) -> Result<Vec<u8>> {
        self.step(|keys| keys.write.take().ok_or(Error::Closed)?.seal(21, &[1, 0]))
    }

    /// A transport EOF alone cannot prove that a response was complete.
    pub fn eof(self) -> Result<()> {
        match self.0 {
            Some(keys) if keys.read.is_none() => Ok(()),
            Some(_) => Err(Error::Truncated),
            None => Err(Error::Closed),
        }
    }
}

#[test]
fn incomplete_ticket_blocks_data_and_shutdown() {
    use ring::{
        aead,
        rand::{SecureRandom, SystemRandom},
    };

    for (kind, bytes) in [(23, b"body".as_slice()), (21, &[1, 0]), (22, &[])] {
        // Fresh test keys let the test peer seal authenticated fragments that
        // a conforming server would never interleave. No exchange is resumed.
        let mut key = [0; 16];
        let mut other = [0; 16];
        let rng = SystemRandom::new();
        rng.fill(&mut key).unwrap();
        rng.fill(&mut other).unwrap();
        let traffic = |bytes: &[u8]| {
            Traffic::new(
                aead::UnboundKey::new(&aead::AES_128_GCM, bytes).unwrap(),
                [0; 12],
            )
        };
        let mut peer = traffic(&key);
        let mut session = Session::new(traffic(&key), traffic(&other));
        let first = peer.seal(22, &[4, 0, 0]).unwrap();
        assert_eq!(session.receive(&first), Ok(Some(Vec::new())));
        let interleaved = peer.seal(kind, bytes).unwrap();
        assert_eq!(session.receive(&interleaved), Err(Error::Unexpected));
        assert_eq!(session.close(), Err(Error::Closed));
        assert_eq!(session.eof(), Err(Error::Closed));
    }
}
