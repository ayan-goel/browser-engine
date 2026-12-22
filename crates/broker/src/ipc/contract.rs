//! What one pipe may carry. Both ends fix the contract before the first
//! byte, so no message can choose weaker rules or another version.
use super::{Delivery, Error, MediaType, Url};
use std::time::Duration;

pub(super) const TOTAL: usize = 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Contract {
    /// Wire 2 for the existing studies. One synthetic origin, no queries.
    Fixture,
    /// Wire 3 for the app. Any named HTTPS origin, then only that origin.
    Public,
}

impl Contract {
    pub fn version(self) -> &'static [u8; 3] {
        match self {
            Self::Fixture => b"BR\x02",
            Self::Public => b"BR\x03",
        }
    }

    /// INVARIANT: The host, the child and the reply reader all call this
    /// function, so the two ends cannot disagree about a destination.
    pub fn admit(self, url: &Url) -> Result<(), Error> {
        let allowed = match self {
            Self::Fixture => Delivery::permits_fixture(url),
            Self::Public => Delivery::permits_public(url),
        };
        allowed.then_some(()).ok_or(Error::Denied)
    }

    /// Characters that keep a name off the pipe before it is parsed. A
    /// fragment belongs to the caller. A query could carry an action, so
    /// only the public contract, which cannot submit one, admits it.
    pub fn refused(self) -> &'static [char] {
        match self {
            Self::Fixture => &['?', '#'],
            Self::Public => &['#'],
        }
    }

    /// The longest one exchange may take at the parent. The public child
    /// ends a fetch itself after 10 s without headers or 30 s in total. The
    /// other 5 s are the studies' whole allowance for launch and transfer,
    /// so a slow site ends as the child's typed timeout.
    pub const fn exchange(self) -> Duration {
        match self {
            Self::Fixture => Duration::from_secs(5),
            Self::Public => Duration::from_secs(35),
        }
    }

    pub fn total(self) -> usize {
        TOTAL
    }

    pub fn check_body(
        self,
        media: MediaType,
        length: usize,
        remaining: usize,
    ) -> Result<(), Error> {
        // Apply the renderer's tighter limits to both ends of this pipe. The
        // complete raster packet still needs its own framing and name checks.
        let limit = match media {
            MediaType::Html => 16 * 1024,
            MediaType::Css => 64 * 1024,
            _ => self.total(),
        };
        if length > limit.min(remaining) {
            return Err(Error::Limit);
        }
        Ok(())
    }

    /// Reduce a child failure to what this pipe can say about this role.
    pub fn report(self, document: bool, error: Error) -> Error {
        match (self, error) {
            // Wire 2 predates the DNS code and keeps its original answer.
            (Self::Fixture, Error::Dns) => Error::Protocol,
            // The document itself resolved, so its page can go on without
            // one part whose later lookup failed.
            (Self::Public, Error::Dns) if !document => Error::Transport,
            (_, error) => error,
        }
    }
}
