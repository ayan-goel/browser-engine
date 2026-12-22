#![forbid(unsafe_code)]
//! Only v4 carries the broker policy and exact page window on every request.
use crate::{Awaiting, Effect, Event, Reason, Ticket};
use protocol::{Error, Failure, Operation, PageFrame, PageScan, Phase};

/// Bound the caller's slice before decoding. A scan has at most 64 names
/// with a two-byte length and 256 bytes each, plus the common header.
pub(crate) fn max_reply(awaiting: Awaiting) -> usize {
    match awaiting {
        Awaiting::Names(_) => 32 + 64 * (2 + 256),
        Awaiting::Pixels(band) => PageFrame::max_reply(band.window()).unwrap_or(0),
    }
}

pub(crate) fn mode(phase: Option<Phase>) -> u8 {
    phase.map_or(3, |phase| phase as u8)
}

fn refused(error: Error) -> Reason {
    match error {
        // The guest refuses documents whose policy or encoding it cannot
        // honor. That is a limit of the browser rather than a crash.
        Error::Rejected(Failure::Document) => Reason::Unsupported,
        _ => Reason::Renderer,
    }
}

/// The complete request for a renderer effect, or none for any other.
pub(crate) fn encode(tab: u64, effect: &Effect) -> Option<Result<Vec<u8>, Reason>> {
    let operation = |ticket: &Ticket| Operation::new(tab, ticket.document, ticket.operation);
    let mut bytes = Vec::new();
    let result = match effect {
        Effect::Scan {
            ticket,
            phase,
            packet,
        } => operation(ticket).and_then(|id| {
            PageScan {
                phase: *phase,
                request: packet.0.clone(),
            }
            .write(&mut bytes, id)
        }),
        Effect::Raster { ticket, packet, .. } => {
            operation(ticket).and_then(|id| packet.request().write(&mut bytes, id))
        }
        _ => return None,
    };
    Some(result.map(|()| bytes).map_err(refused))
}

/// Decode against what the tab expects. The reply never chooses its shape.
pub(crate) fn decode(
    tab: u64,
    ticket: Ticket,
    awaiting: Awaiting,
    reply: Result<&[u8], Reason>,
) -> Event {
    let id = || Operation::new(tab, ticket.document, ticket.operation).map_err(refused);
    match awaiting {
        Awaiting::Names(phase) => Event::Scanned {
            ticket,
            result: reply
                .and_then(|bytes| PageScan::read_names(bytes, id()?, phase).map_err(refused)),
        },
        Awaiting::Pixels(band) => Event::Painted {
            ticket,
            result: reply
                .and_then(|bytes| PageFrame::read(bytes, id()?, band.window()).map_err(refused)),
        },
    }
}
