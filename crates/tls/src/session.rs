use crate::{Error, Result, record::Traffic};

/// Authenticated byte records only. The caller enforces HTTP policy, byte
/// limits and deadlines. Drop the session to cancel without retrying.
pub struct Session(Option<Directions>);

struct Directions {
    read: Option<Traffic>,
    write: Option<Traffic>,
}

impl Session {
    pub(crate) fn new(read: Traffic, write: Traffic) -> Self {
        Self(Some(Directions {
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

    /// Returns Some even for an empty application record. Only an authenticated
    /// close_notify ends the peer's stream. Never interpret an alert as HTTP.
    pub fn receive(&mut self, record: &[u8]) -> Result<Option<Vec<u8>>> {
        self.step(|keys| {
            let reader = keys.read.as_mut().ok_or(Error::Closed)?;
            match reader.open(record)? {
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
