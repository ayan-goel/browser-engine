use super::reply::Content;
use super::wire::{Id, TOTAL, check_body};
use super::{Delivery, Error, Subresource};
use crate::Outcome;
use resources::Url;
use resources::broker::{Broker, Completion, Dispatch, DocumentId, Intent, RequestId};
use std::io::{BufRead, Write};
use std::time::Instant;

/// What one child may load. Fixed by its entry point, never by a message.
pub(crate) struct Rules {
    pub intent: Intent,
    pub broker: fn() -> Broker,
    pub admits: fn(&Url) -> bool,
    /// Characters that keep a name off the pipe before it is parsed.
    pub refused: &'static [char],
}

// Fragments belong to the caller. Queries could carry state from a
// previous action. Neither belongs on this controlled pipe.
const CONTROLLED: Rules = Rules {
    intent: Intent::Controlled,
    broker: Broker::default,
    admits: Delivery::permits_fixture,
    refused: &['?', '#'],
};

/// The test launcher supplies both identities separately from the inherited
/// streams. Only the test executable owns the synthetic peer and trust root.
pub fn serve(
    tab: u64,
    document: u64,
    input: impl BufRead,
    output: impl Write,
    drive: impl FnMut(&mut Broker, Dispatch, &Instant) -> Outcome,
) -> Result<(), Error> {
    serve_with(&CONTROLLED, tab, document, input, output, drive)
}

pub(crate) fn serve_with(
    rules: &Rules,
    tab: u64,
    document: u64,
    mut input: impl BufRead,
    mut output: impl Write,
    mut drive: impl FnMut(&mut Broker, Dispatch, &Instant) -> Outcome,
) -> Result<(), Error> {
    let mut id = Id::first(tab, document)?;
    let mut broker = (rules.broker)();
    let mut base = None;
    let mut remaining = TOTAL;
    let start = Instant::now();
    loop {
        let (kind, name) = id.read_request(&mut input)?;
        // An idle pipe must not charge time to a future request. Exactly
        // one operation may be outstanding, so no sibling can have expired.
        if !broker.advance(start.elapsed())?.is_empty() {
            return Err(Error::Malformed);
        }
        let result = queue(rules, &mut broker, base, kind, &name).and_then(|request| {
            let delivery = load(rules, &mut broker, request, kind, |b, dispatch| {
                drive(b, dispatch, &start)
            })?;
            check_body(delivery.media, delivery.body.len(), remaining)?;
            remaining -= delivery.body.len();
            // Keep only the internal document handle. The scheduler owns the
            // final canonical base, including any accepted redirect.
            base = Some(request.document());
            Ok(delivery)
        });
        let retire = result
            .as_ref()
            .is_err_and(|err| kind.is_none() || !err.local());
        id.write_reply(&mut output, kind, result)?;
        if retire || input.fill_buf()?.is_empty() {
            return Ok(());
        }
        id = id.next()?;
    }
}

fn queue(
    rules: &Rules,
    broker: &mut Broker,
    base: Option<DocumentId>,
    kind: Option<Subresource>,
    name: &str,
) -> Result<RequestId, Error> {
    if name.contains(rules.refused) {
        return Err(Error::Denied);
    }
    match (base, kind) {
        (None, None) => {
            let url = Url::parse(name).map_err(|_| Error::Denied)?;
            if !(rules.admits)(&url) {
                return Err(Error::Denied);
            }
            broker.navigate(None, rules.intent, url)
        }
        (Some(document), Some(role)) => broker.enqueue(document, role, name),
        _ => return Err(Error::Malformed),
    }
    .map_err(Error::from)
}

fn load(
    rules: &Rules,
    broker: &mut Broker,
    request: RequestId,
    role: Option<Subresource>,
    mut drive: impl FnMut(&mut Broker, Dispatch) -> Outcome,
) -> Result<Content, Error> {
    loop {
        // A redirect re-enters dispatch with the same logical request but a
        // new ticket. The scheduler enforces the hop limit and origin checks.
        let work = broker.dispatch().ok_or(Error::Stale)?;
        if work.ticket.request() != request || work.kind != role {
            return Err(Error::Stale);
        }
        // A Location may introduce a query even when the first request
        // was clean. Cancel a refused hop before its next DNS question.
        if !(rules.admits)(&work.url) {
            broker.cancel(request)?;
            return Err(Error::Policy);
        }
        let target = work.url.clone();
        let outcome = drive(broker, work);
        if !outcome.other_timeouts.is_empty() {
            return Err(Error::Stale);
        }
        match outcome.result {
            Ok(Completion::Redirect(_)) => continue,
            Ok(Completion::Loaded(resource))
                if resource.request == request && resource.url == target =>
            {
                return Ok(Content {
                    url: resource.url,
                    media: resource.media,
                    body: resource.body,
                });
            }
            Ok(_) => return Err(Error::Stale),
            Err(error) => return Err(error.into()),
        }
    }
}
