use super::contract::Contract;
use super::reply::Content;
use super::wire::Id;
use super::{Error, Subresource};
use crate::Outcome;
use resources::Url;
use resources::broker::{Broker, Completion, Dispatch, DocumentId, Intent, RequestId, Resource};
use std::io::{BufRead, Write};
use std::time::Instant;

impl Contract {
    pub(super) fn broker(self) -> Broker {
        match self {
            Self::Fixture => Broker::default(),
            Self::Public => Broker::public(),
        }
    }

    fn intent(self) -> Intent {
        match self {
            Self::Fixture => Intent::Controlled,
            Self::Public => Intent::Live,
        }
    }
}

/// The test launcher supplies both identities separately from the inherited
/// streams. Only the test executable owns the synthetic peer and trust root.
pub fn serve(
    tab: u64,
    document: u64,
    input: impl BufRead,
    output: impl Write,
    drive: impl FnMut(&mut Broker, Dispatch, &Instant) -> Outcome,
) -> Result<(), Error> {
    serve_as(Contract::Fixture, tab, document, input, output, drive)
}

/// The app's side of the pipe, for any driver. This selects rules and
/// grants no I/O. Only the caller decides whether a peer is synthetic.
pub fn serve_public(
    tab: u64,
    document: u64,
    input: impl BufRead,
    output: impl Write,
    drive: impl FnMut(&mut Broker, Dispatch, &Instant) -> Outcome,
) -> Result<(), Error> {
    serve_as(Contract::Public, tab, document, input, output, drive)
}

fn serve_as(
    rules: Contract,
    tab: u64,
    document: u64,
    input: impl BufRead,
    output: impl Write,
    drive: impl FnMut(&mut Broker, Dispatch, &Instant) -> Outcome,
) -> Result<(), Error> {
    let serial = Serial {
        rules,
        broker: rules.broker(),
        base: None,
        start: Instant::now(),
        drive,
    };
    answer(rules, tab, document, input, output, serial)
}

/// What gets one file for the pipe's next reply.
pub(super) trait Source {
    /// The pipe stays in sync after a refusal that is local to the page.
    fn load(&mut self, kind: Option<Subresource>, names: &[&str]) -> Result<Content, Error>;
}

/// One request at a time, as the studies and the one-page trial need it.
/// What a request says about later ones is ignored here.
struct Serial<F> {
    rules: Contract,
    broker: Broker,
    base: Option<DocumentId>,
    start: Instant,
    drive: F,
}

impl<F: FnMut(&mut Broker, Dispatch, &Instant) -> Outcome> Source for Serial<F> {
    fn load(&mut self, kind: Option<Subresource>, names: &[&str]) -> Result<Content, Error> {
        // An idle pipe must not charge time to a future request. Exactly
        // one operation may be outstanding, so no sibling can have expired.
        if !self.broker.advance(self.start.elapsed())?.is_empty() {
            return Err(Error::Malformed);
        }
        let request = queue(self.rules, &mut self.broker, self.base, kind, names[0])?;
        let content = load(self.rules, &mut self.broker, request, kind, |b, work| {
            (self.drive)(b, work, &self.start)
        })?;
        // Keep only the internal document handle. The scheduler owns the
        // final canonical base, including any accepted redirect.
        self.base = Some(request.document());
        Ok(content)
    }
}

/// Answer requests in their order until the owner closes the pipe.
pub(super) fn answer(
    rules: Contract,
    tab: u64,
    document: u64,
    mut input: impl BufRead,
    mut output: impl Write,
    mut source: impl Source,
) -> Result<(), Error> {
    let mut id = Id::first(rules, tab, document)?;
    let mut remaining = rules.total();
    loop {
        let (kind, text) = id.read_request(&mut input)?;
        let names: Vec<_> = text.split('\n').collect();
        let result = source.load(kind, &names).and_then(|delivery| {
            rules
                .check_body(delivery.media, delivery.body.len(), remaining)
                .map_err(|_| Error::Oversize)?;
            remaining -= delivery.body.len();
            Ok(delivery)
        });
        let result = result.map_err(|error| rules.report(kind.is_none(), error));
        let retire = result
            .as_ref()
            .is_err_and(|err| kind.is_none() || !err.local_to(rules));
        id.write_reply(&mut output, kind, result)?;
        if retire || input.fill_buf()?.is_empty() {
            return Ok(());
        }
        id = id.next()?;
    }
}

pub(super) fn queue(
    rules: Contract,
    broker: &mut Broker,
    base: Option<DocumentId>,
    kind: Option<Subresource>,
    name: &str,
) -> Result<RequestId, Error> {
    if name.contains(rules.refused()) {
        return Err(Error::Denied);
    }
    match (base, kind) {
        (None, None) => {
            let url = Url::parse(name).map_err(|_| Error::Denied)?;
            rules.admit(&url)?;
            broker.navigate(None, rules.intent(), url)
        }
        (Some(document), Some(role)) => broker.enqueue(document, role, name),
        _ => return Err(Error::Malformed),
    }
    .map_err(Error::from)
}

fn load(
    rules: Contract,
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
        if rules.admit(&work.url).is_err() {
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
            Ok(Completion::Moved(url)) => return Err(Error::Moved(url)),
            Ok(Completion::Loaded(resource))
                if resource.request == request && resource.url == target =>
            {
                return content(rules, broker, resource, role);
            }
            Ok(_) => return Err(Error::Stale),
            Err(error) => return Err(error.into()),
        }
    }
}

/// A finished file and, for the document, what its headers allow.
pub(super) fn content(
    rules: Contract,
    broker: &Broker,
    resource: Resource,
    role: Option<Subresource>,
) -> Result<Content, Error> {
    let request = resource.request;
    Ok(Content {
        style_blocks: if role.is_none() {
            let mut flags = broker.style_blocks(request.document())?;
            // The cheap marker only rules out missing forms. Parse
            // actual controls exclusively in the isolated renderer.
            if rules == Contract::Public
                && broker.permits_search(request.document())?
                && resource
                    .body
                    .windows(5)
                    .any(|b| b.eq_ignore_ascii_case(b"<form"))
            {
                flags |= resources::page::SEARCH;
            }
            if rules == Contract::Public && broker.permits_inline(request.document())? {
                flags |= resources::page::INLINE;
            }
            flags
        } else {
            0
        },
        url: resource.url,
        media: resource.media,
        body: resource.body,
    })
}
