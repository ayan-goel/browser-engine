use std::net::IpAddr;

use super::{Broker, BrokerError, Completion, Failure, Fetch, Mode, Resource, Ticket};
use crate::policy::Demands;
use crate::{Origin, PinnedGet, ResponseDecoder, StaticError, StaticResponse};

impl Broker {
    pub(super) fn slot(&self, ticket: Ticket) -> Result<usize, BrokerError> {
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

    pub fn unresolved_host(&self, ticket: Ticket) -> Result<&str, BrokerError> {
        Ok(self.unresolved_origin(ticket)?.host())
    }

    /// The name a system resolver may look up for this exact hop. Refuse a
    /// second resolution so two answer sets can never compete for one pin.
    pub fn unresolved_origin(&self, ticket: Ticket) -> Result<&Origin, BrokerError> {
        let flight = &self.active[self.slot(ticket)?];
        if flight.decoder.is_some() {
            return Err(BrokerError::AlreadyPinned);
        }
        if flight.queries.is_some() {
            return Err(BrokerError::Resolving);
        }
        Ok(flight.fetch.get.url().origin())
    }

    /// Retain the exact pair in the active hop. Ticket retirement drops both
    /// questions, so a delayed response can never authorize its replacement.
    pub fn questions(
        &mut self,
        ticket: Ticket,
        a_id: u16,
        aaaa_id: u16,
    ) -> Result<&crate::dns::Queries, BrokerError> {
        let index = self.slot(ticket)?;
        let flight = &mut self.active[index];
        if flight.decoder.is_some() {
            return Err(BrokerError::AlreadyPinned);
        }
        if flight.queries.is_some() {
            return Err(BrokerError::Resolving);
        }
        let queries = crate::dns::Queries::new(flight.fetch.get.clone(), a_id, aaaa_id)
            .map_err(BrokerError::Dns)?;
        Ok(flight.queries.insert(queries))
    }

    /// Supply both complete answers after advancing the broker clock.
    pub fn resolve(
        &mut self,
        ticket: Ticket,
        a: &[u8],
        aaaa: &[u8],
    ) -> Result<PinnedGet, BrokerError> {
        let index = self.slot(ticket)?;
        let flight = &mut self.active[index];
        if flight.decoder.is_some() {
            return Err(BrokerError::AlreadyPinned);
        }
        let queries = flight.queries.take().ok_or(BrokerError::NotReady)?;
        let result = queries.pin(a, aaaa).map_err(BrokerError::Dns);
        self.install(index, result)
    }

    /// Supply all synthetic answers for this hop. A rejected answer set
    /// terminates the request without exposing a serialized GET.
    pub fn pin(&mut self, ticket: Ticket, answers: &[IpAddr]) -> Result<PinnedGet, BrokerError> {
        let index = self.slot(ticket)?;
        let flight = &mut self.active[index];
        if flight.decoder.is_some() {
            return Err(BrokerError::AlreadyPinned);
        }
        if flight.queries.is_some() {
            return Err(BrokerError::Resolving);
        }
        let result = flight
            .fetch
            .get
            .clone()
            .pin(answers)
            .map_err(BrokerError::Request);
        self.install(index, result)
    }

    fn install(
        &mut self,
        index: usize,
        result: Result<PinnedGet, BrokerError>,
    ) -> Result<PinnedGet, BrokerError> {
        // A refused pin consumes the flight. The caller cannot retry the
        // same ticket with only a subset of the original answer set.
        match result {
            Ok(pinned) => {
                self.active[index].decoder = Some(match self.mode {
                    Mode::Controlled => ResponseDecoder::new(),
                    Mode::Public => ResponseDecoder::public_page(),
                });
                Ok(pinned)
            }
            Err(error) => {
                self.cancel(self.active[index].fetch.id)?;
                Err(error)
            }
        }
    }

    /// Whether the connection of this finished hop can carry another request.
    pub fn reusable(&self, ticket: Ticket) -> Result<bool, BrokerError> {
        let decoder = &self.active[self.slot(ticket)?].decoder;
        Ok(decoder.as_ref().is_some_and(ResponseDecoder::reusable))
    }

    /// Give up a pin whose kept connection turned out to be closed. The hop
    /// then resolves and connects anew under its original deadlines.
    ///
    /// INVARIANT: Only before the first byte of a response. Afterwards two
    /// connections could both contribute to one answer.
    pub fn unpin(&mut self, ticket: Ticket) -> Result<(), BrokerError> {
        let index = self.slot(ticket)?;
        let decoder = &mut self.active[index].decoder;
        if !decoder.as_ref().is_some_and(ResponseDecoder::untouched) {
            return Err(BrokerError::NotPinned);
        }
        *decoder = None;
        Ok(())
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
        match self.classify(decoder, &fetch) {
            Err(error) => {
                self.retire_unready(fetch.id);
                Err(error)
            }
            Ok((StaticResponse::Redirect(next), _)) => {
                let url = next.url().clone();
                // INVARIANT: One document stays on one origin. Following a
                // move here would let one site's reply choose which address
                // the next site's bytes are shown under.
                if fetch.get.kind().is_none() && url.origin() != fetch.get.url().origin() {
                    self.retire_unready(fetch.id);
                    return Ok(Completion::Moved(url));
                }
                fetch.get = next;
                self.pending.push(fetch);
                Ok(Completion::Redirect(url))
            }
            Ok((StaticResponse::Content { media, body }, demands)) => {
                let url = fetch.get.url().clone();
                if fetch.get.kind().is_none() {
                    let doc = self
                        .documents
                        .get_mut(&fetch.id.document())
                        .ok_or(BrokerError::Stale)?;
                    doc.base = Some(fetch.get);
                    doc.demands = demands;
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

    fn classify(
        &self,
        decoder: ResponseDecoder,
        fetch: &Fetch,
    ) -> Result<(StaticResponse, Demands), BrokerError> {
        if matches!(self.mode, Mode::Controlled) {
            let response = decoder.finish_static(&fetch.get)?;
            return Ok((response, Demands::default()));
        }
        let Some(kind) = fetch.get.kind() else {
            return Ok(decoder.finish_public(&fetch.get)?);
        };
        let document = self.document(fetch.id.document())?;
        let page = document.base.as_ref().ok_or(BrokerError::NotReady)?;
        let (response, next) = decoder.finish_public(&fetch.get)?;
        if let StaticResponse::Redirect(get) = &response
            && !document
                .demands
                .permits(kind, get.url(), page.url().origin(), true)
        {
            return Err(BrokerError::Forbidden);
        }
        Ok((response, next))
    }
}
