#![forbid(unsafe_code)]

/// Why a navigation or a resource stopped, in terms a person can act on.
/// Carries no text from a page, a peer or a rejected address.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reason {
    Address,
    Dns,
    Connection,
    Certificate,
    Status(u16),
    Unsupported,
    TooLarge,
    Renderer,
    /// The renderer answered with bytes that break its contract. Nothing it
    /// sends about this page is worth another try.
    Garbled,
    TimedOut,
    /// One of the browser's own services is gone or broke its contract.
    Unavailable,
}

impl Reason {
    /// A repeat may help only when the refusal was not a policy decision.
    /// Offering one for a certificate would look like an override.
    pub fn retryable(self) -> bool {
        match self {
            Self::Dns
            | Self::Connection
            | Self::Status(_)
            | Self::Renderer
            | Self::Garbled
            | Self::TimedOut
            | Self::Unavailable => true,
            Self::Address | Self::Certificate | Self::Unsupported | Self::TooLarge => false,
        }
    }
}

/// The broker's typed refusals, kept apart from [`Reason`] because two of
/// them read the same to a person yet leave the service in different states.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BrokerFailure {
    Denied,
    Dns,
    Transport,
    Protocol,
    Certificate,
    Status(u16),
    Policy,
    Limit,
    Timeout,
    /// The service exited, was interrupted or sent an invalid receipt.
    Lost,
}

impl BrokerFailure {
    pub fn reason(self) -> Reason {
        match self {
            Self::Denied => Reason::Address,
            Self::Dns => Reason::Dns,
            Self::Transport | Self::Protocol => Reason::Connection,
            Self::Certificate => Reason::Certificate,
            Self::Status(code) => Reason::Status(code),
            Self::Policy => Reason::Unsupported,
            Self::Limit => Reason::TooLarge,
            Self::Timeout => Reason::TimedOut,
            Self::Lost => Reason::Unavailable,
        }
    }

    /// INVARIANT: matches the refusals after which the public broker keeps
    /// its document. Any other one has already retired the child, so
    /// omitting the resource would send the next fetch to a dead pipe.
    pub(crate) fn local(self) -> bool {
        matches!(
            self,
            Self::Denied
                | Self::Transport
                | Self::Protocol
                | Self::Timeout
                | Self::Certificate
                | Self::Status(_)
                | Self::Policy
        )
    }
}
