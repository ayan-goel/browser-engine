use super::{Contract, Error};
use crate::Error as Driver;
use resources::broker::BrokerError;
use resources::{HttpError, StaticError, dns};
use std::io::ErrorKind;

impl Error {
    pub(crate) fn local(&self) -> bool {
        // Only complete, recoverable refusals keep a subresource pipe in
        // sync. A timeout always invalidates the entire generation.
        matches!(self, Self::Denied) || self.can_omit_resource()
    }

    /// Real sites lose single files in every possible way. Only the public
    /// contract continues, because its hop is retired and its pipe in sync.
    /// A child that is gone, or a page over its total, still ends the page.
    pub(super) fn local_to(&self, contract: Contract) -> bool {
        self.local()
            || (contract == Contract::Public && matches!(self, Self::Timeout | Self::Protocol))
    }

    /// Use only after a sequence-checked subresource fetch. Denied may
    /// originate before dispatch, so it cannot consume a receipt slot.
    pub fn can_omit_resource(&self) -> bool {
        matches!(
            self,
            Self::Missing
                | Self::HttpStatus(_)
                | Self::Policy
                | Self::Oversize
                | Self::Certificate
                | Self::Transport
        )
    }

    pub(super) fn status(code: u16) -> Self {
        // The static policy consumes 200 and supported redirects itself.
        // Reject impossible terminal statuses even from the private pipe.
        match code {
            200 | 301 | 302 | 303 | 307 | 308 => Self::Malformed,
            404 => Self::Missing,
            201..=599 => Self::HttpStatus(code),
            _ => Self::Malformed,
        }
    }
}

impl From<Driver> for Error {
    fn from(error: Driver) -> Self {
        // Never forward a peer's diagnostic, certificate, headers or body.
        match error {
            Driver::Cancelled => Self::Cancelled,
            Driver::Io(ErrorKind::TimedOut) | Driver::Lookup(ErrorKind::TimedOut) => Self::Timeout,
            Driver::Lookup(_) => Self::Dns,
            Driver::Io(_) => Self::Transport,
            Driver::PeerMismatch => Self::Policy,
            Driver::DatagramSize => Self::Protocol,
            Driver::Broker(error) | Driver::Exchange(transport::Error::Broker(error)) => {
                error.into()
            }
            Driver::Exchange(transport::Error::Tls(
                tls::Error::Certificate
                | tls::Error::Clock
                | tls::Error::Name
                | tls::Error::Signature,
            )) => Self::Certificate,
            Driver::Exchange(transport::Error::Tls(tls::Error::Truncated)) => Self::Transport,
            Driver::Exchange(_) => Self::Protocol,
        }
    }
}

impl From<BrokerError> for Error {
    fn from(error: BrokerError) -> Self {
        match error {
            BrokerError::HeaderTimeout | BrokerError::TotalTimeout => Self::Timeout,
            BrokerError::Denied => Self::Denied,
            BrokerError::Transport => Self::Transport,
            BrokerError::Capacity | BrokerError::IdExhausted => Self::Limit,
            BrokerError::Response(StaticError::Status(code)) => Self::status(code),
            // Report exhausted budgets without sending response details.
            // All framing failures retire the generation, including limits.
            BrokerError::Response(StaticError::Framing(cause)) => match cause {
                HttpError::BodyLimit | HttpError::DecodedLimit => Self::Oversize,
                HttpError::FieldLimit | HttpError::MetadataLimit | HttpError::DocumentLimit => {
                    Self::Limit
                }
                HttpError::Cancelled => Self::Cancelled,
                // The peer said goodbye in the middle of its own message.
                HttpError::Truncated => Self::Transport,
                _ => Self::Protocol,
            },
            BrokerError::Response(_)
            | BrokerError::Request(_)
            | BrokerError::Forbidden
            | BrokerError::Dns(dns::Error::Request(_)) => Self::Policy,
            BrokerError::Dns(_) => Self::Dns,
            BrokerError::Stale => Self::Stale,
            _ => Self::Malformed,
        }
    }
}
