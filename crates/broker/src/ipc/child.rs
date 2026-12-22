use super::wire::{Id, TOTAL, check_body};
use super::{Delivery, Error, Subresource};
use crate::Outcome;
use resources::broker::{Broker, BrokerError, Completion, Dispatch, DocumentId, Intent, RequestId};
use resources::{StaticError, Url};
use std::io::{BufRead, Write};
use std::time::Instant;

/// The test launcher supplies both identities separately from the inherited
/// streams. Only the test executable owns the synthetic peer and trust root.
pub fn serve(
    tab: u64,
    document: u64,
    mut input: impl BufRead,
    mut output: impl Write,
    mut drive: impl FnMut(&mut Broker, Dispatch, &Instant) -> Outcome,
) -> Result<(), Error> {
    let mut id = Id::first(tab, document)?;
    let mut broker = Broker::default();
    let mut base = None;
    let mut remaining = TOTAL;
    let start = Instant::now();
    loop {
        let (kind, name) = id.read_request(&mut input)?;
        // An idle pipe must not charge time to a future request. Exactly
        // one operation may be outstanding, so no sibling can have expired.
        if !broker
            .advance(start.elapsed())
            .map_err(|_| Error::Failed)?
            .is_empty()
        {
            return Err(Error::Failed);
        }
        let result = queue(&mut broker, base, kind, &name).and_then(|request| {
            let delivery = load(&mut broker, request, |b, dispatch| {
                drive(b, dispatch, &start)
            })?;
            check_body(delivery.media, delivery.body.len(), remaining)?;
            remaining -= delivery.body.len();
            // Keep only the internal document handle. The scheduler owns the
            // final canonical base, including any accepted redirect.
            base = Some(request.document());
            Ok(delivery)
        });
        let retire = (kind.is_none() && result.is_err())
            || matches!(result, Err(Error::Cancelled | Error::Limit));
        id.write_reply(&mut output, result)?;
        if retire || input.fill_buf()?.is_empty() {
            return Ok(());
        }
        id = id.next()?;
    }
}

fn queue(
    broker: &mut Broker,
    base: Option<DocumentId>,
    kind: Option<Subresource>,
    name: &str,
) -> Result<RequestId, Error> {
    match (base, kind) {
        (None, None) => {
            let url = Url::parse(name).map_err(|_| Error::Denied)?;
            // The controlled peer is the only destination. Deny other names
            // and ports before scheduling even a synthetic DNS question.
            if url.origin().host() != "fixture.test" || url.origin().port() != Some(443) {
                return Err(Error::Denied);
            }
            broker.navigate(None, Intent::Controlled, url)
        }
        (Some(document), Some(role)) => broker.enqueue(document, role, name),
        _ => return Err(Error::Malformed),
    }
    .map_err(|_| Error::Denied)
}

fn load(
    broker: &mut Broker,
    request: RequestId,
    mut drive: impl FnMut(&mut Broker, Dispatch) -> Outcome,
) -> Result<Delivery, Error> {
    loop {
        // A redirect re-enters dispatch with the same logical request but a
        // new ticket. The scheduler enforces the hop limit and origin checks.
        let work = broker.dispatch().ok_or(Error::Stale)?;
        if work.ticket.request() != request {
            return Err(Error::Stale);
        }
        let outcome = drive(broker, work);
        if !outcome.other_timeouts.is_empty() {
            return Err(Error::Stale);
        }
        match outcome.result {
            Ok(Completion::Redirect(_)) => continue,
            Ok(Completion::Loaded(resource)) if resource.request == request => {
                return Ok(Delivery {
                    media: resource.media,
                    body: resource.body,
                });
            }
            Ok(_) => return Err(Error::Stale),
            Err(crate::Error::Broker(BrokerError::Response(StaticError::Status(404)))) => {
                return Err(Error::Missing);
            }
            Err(crate::Error::Cancelled) => return Err(Error::Cancelled),
            Err(crate::Error::Broker(BrokerError::Denied)) => return Err(Error::Denied),
            Err(_) => return Err(Error::Failed),
        }
    }
}
