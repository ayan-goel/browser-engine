#![forbid(unsafe_code)]
//! Only v4 carries the broker policy and exact page window on every request.
use crate::{Awaiting, Band, Effect, Event, Reason, Ticket};
use protocol::{Error, Failure, Operation, PageFrame, PageScan, Phase, Scale, ScriptReply};

/// Bound the caller's slice before decoding.
pub(crate) fn max_reply(awaiting: Awaiting) -> usize {
    match awaiting {
        Awaiting::Names(_) => PageScan::MAX_REPLY,
        Awaiting::Scripts => ScriptReply::MAX_REPLY,
        Awaiting::Pixels(band) => PageFrame::max_reply(band.window()).unwrap_or(0),
    }
}

/// The launcher's name for one run of a page's scripts.
pub(crate) const SCRIPT_MODE: u8 = 12;

pub(crate) fn scan_mode(phase: Phase) -> u8 {
    phase as u8
}

/// The launcher's name for this raster. It matches the request's own tag.
pub(crate) fn raster_mode(band: Band) -> u8 {
    if band.viewport.left().is_some() {
        10
    } else if band.viewport.scale() == Scale::ONE {
        3
    } else {
        9
    }
}

fn refused(error: Error) -> Reason {
    match error {
        // The guest refuses documents whose policy or encoding it cannot
        // honor. That is a limit of the browser rather than a crash.
        Error::Rejected(Failure::Document) => Reason::Unsupported,
        Error::Rejected(_) => Reason::Renderer,
        _ => Reason::Garbled,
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
        Effect::Raster {
            ticket,
            band,
            packet,
        } => operation(ticket).and_then(|id| match (band.viewport.scale(), band.viewport.left()) {
            (scale, Some(left)) => packet.request().write_panned(&mut bytes, id, scale, left),
            (Scale::ONE, None) => packet.request().write(&mut bytes, id),
            (scale, None) => packet.request().write_scaled(&mut bytes, id, scale),
        }),
        Effect::Script { ticket, request } => {
            operation(ticket).and_then(|id| request.write(&mut bytes, id))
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
        Awaiting::Scripts => Event::Scripted {
            ticket,
            result: reply.and_then(|bytes| ScriptReply::read(bytes, id()?).map_err(refused)),
        },
        Awaiting::Pixels(band) => Event::Painted {
            ticket,
            result: reply.and_then(|bytes| match band.viewport.left() {
                Some(left) => {
                    PageFrame::read_panned(bytes, id()?, band.window(), left).map_err(refused)
                }
                None => PageFrame::read(bytes, id()?, band.window()).map_err(refused),
            }),
        },
    }
}
