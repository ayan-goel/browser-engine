//! Sender side of the offline exchange. Never accept HTML or a policy
//! decision from the page, a caller's buffer or a prior delivery.
use super::wire::{Binding, HEADER, View};
use resources::MediaType;
use resources::broker::{Broker, Completion, InlineScripts, RequestId, Ticket};
use std::io::Write;
use std::sync::{Arc, Weak};

#[path = "incoming.rs"]
pub mod incoming;
pub use incoming::Awaiting;

// INVARIANT: only the host retains a strong reference. A replacement
// with the same dimensions must never revive a transfer from an old view.
pub struct Destination(Arc<View>);

pub struct Pending {
    target: Weak<View>,
    request: RequestId,
}

// Neither object is cloneable. The final body cannot be replaced by a
// different document between acceptance and the single send attempt.
pub struct Offer {
    target: Weak<View>,
    request: RequestId,
    binding: Binding,
    body: Vec<u8>,
}

impl Pending {
    pub fn start(view: View, request: RequestId) -> (Destination, Self) {
        let host = Destination(Arc::new(view));
        let target = Arc::downgrade(&host.0);
        (host, Self { target, request })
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
        // Finish the broker ticket even if the destination disappeared,
        // but never let the offer itself prolong the life of the view.
        let view = *self.target.upgrade()?;
        Some(Offer {
            target: self.target,
            request: self.request,
            binding: Binding::new(
                view,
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
        let mut active = |sent| active(sent) && self.target.strong_count() != 0;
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
            target: self.target,
            request: self.request,
            binding: self.binding,
        })
    }
}
