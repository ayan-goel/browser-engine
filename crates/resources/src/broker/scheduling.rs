use std::time::Duration;

use super::{Broker, BrokerError, Dispatch, Failure, Fetch, Flight, Mode, Ticket};
use crate::{ResponseDecoder, Subresource};

const ACTIVE_LIMIT: usize = 16;
const DOCUMENT_LIMIT: usize = 8;
const ORIGIN_LIMIT: usize = 8;
const HEADER_TIME: Duration = Duration::from_secs(10);
const TOTAL_TIME: Duration = Duration::from_secs(30);
/// A page waits for its parts, so one dead host must not hold it for long.
const PART_HEADERS: Duration = Duration::from_secs(5);
const PART_TOTAL: Duration = Duration::from_secs(10);

impl Flight {
    fn awaiting_headers(&self) -> bool {
        !self
            .decoder
            .as_ref()
            .is_some_and(ResponseDecoder::headers_received)
    }
}

impl Broker {
    /// Reserve a slot before considering any supplied answers. The caller
    /// must pin this ticket, report a failure, cancel it or advance time.
    pub fn dispatch(&mut self) -> Option<Dispatch> {
        if self.active.len() >= ACTIVE_LIMIT {
            return None;
        }
        // A bounded scan preserves FIFO ties without a second priority index.
        // Skip blocked origins so one busy site cannot idle the whole broker.
        let (index, _) = self
            .pending
            .iter()
            .enumerate()
            .filter(|(_, fetch)| self.eligible(fetch))
            .min_by_key(|(_, fetch)| match fetch.get.kind() {
                None => 0,
                Some(Subresource::Style) => 1,
                Some(Subresource::Script | Subresource::Code | Subresource::Data) => 2,
                Some(Subresource::Image) => 3,
            })?;
        let fetch = self.pending.remove(index);
        let dispatch = Dispatch {
            ticket: fetch.ticket(),
            url: fetch.get.url().clone(),
            kind: fetch.get.kind(),
        };
        self.active.push(Flight {
            fetch,
            dispatched: self.now,
            decoder: None,
            queries: None,
        });
        Some(dispatch)
    }

    fn eligible(&self, fetch: &Fetch) -> bool {
        let mut document = 0;
        let mut origin = 0;
        for flight in &self.active {
            let other = &flight.fetch;
            if other.id.document() == fetch.id.document() {
                document += 1;
            }
            if other.get.url().origin() == fetch.get.url().origin() {
                origin += 1;
            }
        }
        document < DOCUMENT_LIMIT && origin < ORIGIN_LIMIT
    }

    /// Time left for this hop at the last clock tick. A driver that waits no
    /// longer than this cannot sleep through the header or total deadline.
    pub fn remaining(&self, ticket: Ticket) -> Result<Duration, BrokerError> {
        let flight = &self.active[self.slot(ticket)?];
        let (headers, total) = self.limits(&flight.fetch);
        let total = total.saturating_sub(self.now - flight.fetch.queued);
        if flight.awaiting_headers() {
            return Ok(total.min(headers.saturating_sub(self.now - flight.dispatched)));
        }
        Ok(total)
    }

    /// The longest wait for a complete header and for the whole response.
    fn limits(&self, fetch: &Fetch) -> (Duration, Duration) {
        match (&self.mode, fetch.get.kind()) {
            (Mode::Public, Some(_)) => (PART_HEADERS, PART_TOTAL),
            _ => (HEADER_TIME, TOTAL_TIME),
        }
    }

    /// Set elapsed time since the controlled run began, including idle ticks.
    /// Reports each timeout once, freeing its slot before returning.
    #[must_use = "Handle timed-out requests before delivering more events."]
    pub fn advance(&mut self, now: Duration) -> Result<Vec<Failure>, BrokerError> {
        if now < self.now {
            return Err(BrokerError::ClockReversed);
        }
        self.now = now;
        let mut failures = Vec::new();
        for fetch in &self.pending {
            if now - fetch.queued > self.limits(fetch).1 {
                failures.push(Failure {
                    request: fetch.id,
                    error: BrokerError::TotalTimeout,
                });
            }
        }
        for flight in &self.active {
            // Inclusive limits permit a final byte exactly at the deadline.
            // Total time takes precedence when a tick crosses both limits.
            let (headers, total) = self.limits(&flight.fetch);
            let error = if now - flight.fetch.queued > total {
                BrokerError::TotalTimeout
            } else if now - flight.dispatched > headers && flight.awaiting_headers() {
                BrokerError::HeaderTimeout
            } else {
                continue;
            };
            failures.push(Failure {
                request: flight.fetch.id,
                error,
            });
        }
        for failure in &failures {
            self.cancel(failure.request)?;
        }
        Ok(failures)
    }
}
