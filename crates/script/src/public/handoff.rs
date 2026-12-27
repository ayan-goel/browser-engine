//! Sender side of the offline exchange. Never accept HTML or a policy
//! decision from the page, a caller's buffer or a prior delivery.
use super::wire::{Binding, HEADER, View};
use resources::MediaType;
use resources::broker::{Broker, Completion, InlineScripts, RequestId, Ticket};
use std::io::{Read, Write};
use std::process::ExitStatus;

pub struct Pending {
    view: View,
    request: RequestId,
}

// Neither object is cloneable. The final body cannot be replaced by a
// different document between acceptance and the single send attempt.
pub struct Offer {
    request: RequestId,
    binding: Binding,
    body: Vec<u8>,
}

impl Pending {
    pub fn new(view: View, request: RequestId) -> Self {
        Self { view, request }
    }

    pub fn finish(self, broker: &mut Broker, ticket: Ticket) -> Option<Offer> {
        if ticket.request() != self.request {
            return None;
        }
        // Only the scheduler can finish a still-current pinned hop.
        // An intermediate redirect has no document policy to offer.
        let Completion::Loaded(resource) = broker.finish(ticket).ok()? else {
            // The scheduler requeues redirects. This terminal consumer
            // cannot follow one or leave work for another operation.
            broker.cancel(self.request).ok()?;
            return None;
        };
        let document = self.request.document();
        if resource.request != self.request
            || resource.media != MediaType::Html
            || broker.inline_script_policy(document).ok()? != InlineScripts::Candidate
        {
            return None;
        }
        Some(Offer {
            request: self.request,
            binding: Binding::new(
                self.view,
                broker.style_blocks(document).ok()?,
                resource.body.len(),
            )?,
            body: resource.body,
        })
    }
}

impl Offer {
    pub fn binding(&self) -> Binding {
        self.binding
    }

    pub fn send(self, broker: &Broker, ready: &[u8], out: impl Write) -> Option<Awaiting> {
        self.send_while(broker, ready, out, |_| true)
    }

    pub fn send_while(
        self,
        broker: &Broker,
        ready: &[u8],
        mut out: impl Write,
        mut active: impl FnMut(usize) -> bool,
    ) -> Option<Awaiting> {
        let document = self.request.document();
        // INVARIANT: a late readiness message cannot revive an offer.
        // Check all evidence before the first byte and never retry a write.
        if ready != self.binding.ready()
            || broker.inline_script_policy(document).ok()? != InlineScripts::Candidate
        {
            return None;
        }
        // Bound the next write to 1/16 of the maximum HTML body. A short
        // write must return to the cancellation check, even inside a header.
        // A blocked syscall still needs the owner's independent deadline.
        let mut sent = 0;
        let opening = self.binding.opening();
        // Preserve the same body boundaries even after a short write.
        for mut remaining in std::iter::once(opening.as_slice()).chain(self.body.chunks(4096)) {
            while !remaining.is_empty() {
                if !active(sent) {
                    return None;
                }
                let n = out.write(remaining).ok()?;
                if n == 0 || n > remaining.len() {
                    return None;
                }
                remaining = &remaining[n..];
                sent += n;
            }
        }
        if !active(sent) {
            return None;
        }
        out.flush().ok()?;
        // Cancellation during flush retires the receiver even if the
        // child already has every byte. Delivery cannot be undone.
        if !active(sent) {
            return None;
        }
        Some(Awaiting {
            request: self.request,
            binding: self.binding,
        })
    }
}

// Consume the reply once. A partial read, surplus byte or late exit
// cannot leave an object that the owner can try to publish later.
pub struct Awaiting {
    request: RequestId,
    binding: Binding,
}

pub struct PendingFrame {
    request: RequestId,
    pixels: Vec<u8>,
}

impl Awaiting {
    pub fn read(self, input: impl Read) -> Option<PendingFrame> {
        self.read_while(input, |_| true)
    }

    pub fn read_while(
        self,
        mut input: impl Read,
        mut active: impl FnMut(usize) -> bool,
    ) -> Option<PendingFrame> {
        let mut header = [0; HEADER];
        fill(&mut input, &mut header, 0, &mut active)?;
        // Never allocate a surface from a stale or unverified header.
        if header != self.binding.frame_header() || !active(HEADER) {
            return None;
        }
        let mut pixels = vec![0; self.binding.pixel_bytes()];
        fill(&mut input, &mut pixels, HEADER, &mut active)?;
        // EOF can block after the last pixel. Check the operation again
        // before creating anything that can later release the surface.
        let total = HEADER + pixels.len();
        if !active(total) || input.read(&mut [0]).ok()? != 0 || !active(total) {
            return None;
        }
        Some(PendingFrame {
            request: self.request,
            pixels,
        })
    }
}

fn fill(
    input: &mut impl Read,
    bytes: &mut [u8],
    mut count: usize,
    active: &mut impl FnMut(usize) -> bool,
) -> Option<()> {
    // One check per 64 KiB at most, or sooner on a short read. This
    // costs 256 checks on a full 16 MiB frame even with a fast reader.
    for mut chunk in bytes.chunks_mut(64 * 1024) {
        while !chunk.is_empty() {
            if !active(count) {
                return None;
            }
            let n = input.read(chunk).ok()?;
            if n == 0 || n > chunk.len() {
                return None;
            }
            count += n;
            chunk = &mut chunk[n..];
        }
    }
    Some(())
}

impl PendingFrame {
    pub fn release(self, broker: &Broker, status: ExitStatus) -> Option<Vec<u8>> {
        // INVARIANT: the owner must reap this frame's child. A complete
        // frame can precede a failed exit or a navigation in another tab.
        let policy = broker.inline_script_policy(self.request.document()).ok()?;
        (status.success() && policy == InlineScripts::Candidate).then_some(self.pixels)
    }
}
