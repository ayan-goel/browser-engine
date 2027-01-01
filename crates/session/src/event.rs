#![forbid(unsafe_code)]
use crate::{BrokerFailure, Reason, Ticket, Viewport};
use protocol::References;
use resources::{MediaType, Url};

/// A checked broker receipt. The caller must already have authenticated the
/// service and matched the receipt to the ticket it was given.
pub struct Received {
    pub final_url: Url,
    pub media: MediaType,
    pub body: Vec<u8>,
    /// Only HTML may carry inline style restrictions and a search grant.
    pub style_blocks: u8,
}

/// A validated renderer reply. Still untrusted in meaning: a link is only
/// a suggestion and the title is only text.
pub use protocol::PageFrame as Painted;

pub enum Event {
    /// Absolute address from trusted shell input, already classified there.
    Navigate {
        address: String,
    },
    /// A click in a published frame, in that frame's pixels.
    Activate {
        document: u64,
        operation: u64,
        x: u16,
        y: u16,
    },
    /// Explicit confirmation in trusted UI. The document supplies neither
    /// the text nor an arbitrary URL to submit it to.
    Search {
        ticket: Ticket,
        x: u16,
        y: u16,
        text: String,
    },
    Back,
    Forward,
    Reload,
    Retry {
        offer: u64,
    },
    Stop,
    Close,
    Resize(Viewport),
    Scroll {
        document: u64,
        offset: u32,
    },
    /// Operation one answers the document. Later ones answer a fetch.
    /// A trusted two-axis wheel event, in the requested view's pixels.
    Pan {
        document: u64,
        delta: i32,
        offset: u32,
    },
    Broker {
        ticket: Ticket,
        result: Result<Received, BrokerFailure>,
    },
    Scanned {
        ticket: Ticket,
        result: Result<References, Reason>,
    },
    Scripted {
        ticket: Ticket,
        result: Result<protocol::ScriptReply, Reason>,
    },
    Painted {
        ticket: Ticket,
        result: Result<Painted, Reason>,
    },
}
