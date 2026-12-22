#![forbid(unsafe_code)]
//! The only module that knows a renderer wire version. Adopting page
//! packets v4 (ADR 094) changes this file and the type inside [`Packet`].
use crate::{Awaiting, Band, Effect, Event, Packet, Painted, Reason, Ticket};
use protocol::{Discovery, Error, Failure, Operation, Phase, RasterFrame, References};

/// The launcher's largest reply: header, 16 MiB of pixels and hit records.
pub(crate) const MAX_REPLY: usize = (16 << 20) + (64 << 10) + 36;

/// Request tags shared with page packets v4 and the launcher's mode.
pub(crate) fn mode(phase: Option<Phase>) -> u8 {
    match phase {
        Some(Phase::Sheets) => 1,
        Some(Phase::Images) => 2,
        None => 3,
    }
}

fn refused(error: Error) -> Reason {
    match error {
        // The guest refuses documents whose policy or encoding it cannot
        // honor. That is a limit of the browser rather than a crash.
        Error::Rejected(Failure::Document) => Reason::Unsupported,
        _ => Reason::Renderer,
    }
}

/// The complete request for a renderer effect, or `None` for any other.
pub(crate) fn encode(tab: u64, effect: &Effect) -> Option<Result<Vec<u8>, Reason>> {
    let (ticket, written) = match effect {
        Effect::Scan {
            ticket,
            phase,
            packet,
        } => (*ticket, Written::Scan(*phase, packet)),
        Effect::Raster {
            ticket,
            band,
            packet,
        } => (*ticket, Written::Raster(*band, packet)),
        _ => return None,
    };
    let mut bytes = Vec::new();
    let result = Operation::new(tab, ticket.document, ticket.operation)
        .and_then(|id| written.write(&mut bytes, id));
    Some(result.map(|()| bytes).map_err(|_| Reason::Renderer))
}

enum Written<'a> {
    Scan(Phase, &'a Packet),
    Raster(Band, &'a Packet),
}

impl Written<'_> {
    fn write(self, bytes: &mut Vec<u8>, id: Operation) -> Result<(), Error> {
        match self {
            Self::Scan(phase, packet) => Discovery {
                phase,
                request: packet.0.clone(),
            }
            .write(bytes, id),
            Self::Raster(band, packet) => {
                // Version 2 has no offset. Refuse rather than draw the top
                // of the page where another part of it belongs.
                if band.offset != 0 {
                    return Err(Error::Unauthorized);
                }
                let mut request = packet.0.clone();
                request.width = band.viewport.width();
                request.height = band.viewport.height();
                request.write(bytes, id)
            }
        }
    }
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
            result: reply.and_then(|bytes| References::read(bytes, id()?, phase).map_err(refused)),
        },
        Awaiting::Pixels(band) => Event::Painted {
            ticket,
            result: reply.and_then(|bytes| {
                let (width, height) = (band.viewport.width(), band.viewport.height());
                let frame = RasterFrame::read(bytes, id()?, width, height).map_err(refused)?;
                // Version 2 reports neither extent nor title. Treating the
                // frame as the whole page never requests a second band.
                Ok(Painted {
                    frame,
                    height: height.into(),
                    title: String::new(),
                })
            }),
        },
    }
}
