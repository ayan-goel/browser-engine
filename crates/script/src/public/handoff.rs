//! Sender side of the offline exchange. Never accept HTML or a policy
//! decision from the page, a caller's buffer or a prior delivery.
use super::wire::{Binding, View};
use resources::MediaType;
use resources::broker::{Broker, Completion, InlineScripts, RequestId, Ticket};
use std::io::Write;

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

    pub fn send(self, broker: &Broker, ready: &[u8], mut out: impl Write) -> Option<()> {
        let document = self.request.document();
        // INVARIANT: a late readiness message cannot revive an offer.
        // Check all evidence before the first byte and never retry a write.
        if ready != self.binding.ready()
            || broker.inline_script_policy(document).ok()? != InlineScripts::Candidate
        {
            return None;
        }
        out.write_all(&self.binding.opening()).ok()?;
        out.write_all(&self.body).ok()?;
        out.flush().ok()
    }
}
