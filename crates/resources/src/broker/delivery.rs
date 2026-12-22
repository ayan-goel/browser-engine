use std::net::IpAddr;

use super::{Broker, BrokerError, Completion, Failure, Resource, Ticket};
use crate::{PinnedGet, ResponseDecoder, StaticError, StaticResponse};

impl Broker {
    fn slot(&self, ticket: Ticket) -> Result<usize, BrokerError> {
        // INVARIANT: Check the exact hop before any mutation, including
        // failures. A delayed error must not retire a newer redirect.
        self.active
            .iter()
            .position(|a| a.fetch.ticket() == ticket)
            .ok_or(BrokerError::Stale)
    }

    /// Check the generation and redirect hop even before HTTP has bytes.
    /// A late handshake must not authorize a GET after cancellation.
    pub fn check_pinned(&self, ticket: Ticket) -> Result<(), BrokerError> {
        let index = self.slot(ticket)?;
        self.active[index]
            .decoder
            .as_ref()
            .map(|_| ())
            .ok_or(BrokerError::NotPinned)
    }

    /// Supply all synthetic answers for this hop. A rejected answer set
    /// terminates the request without exposing a serialized GET.
    pub fn pin(&mut self, ticket: Ticket, answers: &[IpAddr]) -> Result<PinnedGet, BrokerError> {
        let index = self.slot(ticket)?;
        let flight = &mut self.active[index];
        if flight.decoder.is_some() {
            return Err(BrokerError::AlreadyPinned);
        }
        match flight.fetch.get.clone().pin(answers) {
            Ok(pinned) => {
                flight.decoder = Some(ResponseDecoder::new());
                Ok(pinned)
            }
            Err(error) => {
                self.cancel(ticket.request())?;
                Err(BrokerError::Request(error))
            }
        }
    }

    pub fn transport_failed(&mut self, ticket: Ticket) -> Result<Failure, BrokerError> {
        self.slot(ticket)?;
        self.cancel(ticket.request())?;
        Ok(Failure {
            request: ticket.request(),
            error: BrokerError::Transport,
        })
    }

    /// A true boundary still requires finish. Any subsequent bytes fail closed.
    pub fn push(&mut self, ticket: Ticket, bytes: &[u8]) -> Result<bool, BrokerError> {
        let index = self.slot(ticket)?;
        let decoder = self.active[index]
            .decoder
            .as_mut()
            .ok_or(BrokerError::NotPinned)?;
        let document = self
            .documents
            .get_mut(&ticket.request().document())
            .ok_or(BrokerError::Stale)?;
        match decoder.push_for_document(bytes, &mut document.budget) {
            Ok(done) => Ok(done),
            Err(error) => {
                self.cancel(ticket.request())?;
                Err(StaticError::Framing(error).into())
            }
        }
    }

    /// Consume the current hop once. Successful redirects rejoin the queue
    /// with the original total deadline and no inherited peer or decoder.
    pub fn finish(&mut self, ticket: Ticket) -> Result<Completion, BrokerError> {
        let index = self.slot(ticket)?;
        let decoder = self.active[index]
            .decoder
            .take()
            .ok_or(BrokerError::NotPinned)?;
        let mut fetch = self.active.swap_remove(index).fetch;
        match decoder.finish_static(&fetch.get) {
            Err(error) => {
                self.retire_unready(fetch.id);
                Err(error.into())
            }
            Ok(StaticResponse::Redirect(next)) => {
                let url = next.url().clone();
                fetch.get = next;
                self.pending.push(fetch);
                Ok(Completion::Redirect(url))
            }
            Ok(StaticResponse::Content { media, body }) => {
                let url = fetch.get.url().clone();
                if fetch.get.kind().is_none() {
                    let doc = self
                        .documents
                        .get_mut(&fetch.id.document())
                        .ok_or(BrokerError::Stale)?;
                    doc.base = Some(fetch.get);
                }
                Ok(Completion::Loaded(Resource {
                    request: fetch.id,
                    url,
                    media,
                    body,
                }))
            }
        }
    }
}
