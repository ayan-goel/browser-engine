#![forbid(unsafe_code)]
mod kept;
mod replies;
mod search;
mod travel;

use crate::effect::label;
use crate::history::{History, Plan};
use crate::load::{Context, Load};
use crate::surface::Surface;
use crate::{Band, Counter, Effect, Event, Ticket, Viewport};
use protocol::Phase;
use resources::Url;

/// One tab. At most two documents are live: the committed page and one
/// provisional load. Every other document number is retired for good.
pub struct Tab {
    context: Context,
    documents: Counter,
    history: History,
    page: Option<Surface>,
    kept: Vec<kept::Kept>,
    search_allowed: bool,
    load: Option<Load>,
    /// A failed movement kept for one explicit repeat.
    offer: Option<(u64, Plan)>,
    closed: bool,
    /// The page still has the view from before the current load began.
    behind: bool,
}

/// What a renderer reply must contain, for the code that decodes it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Awaiting {
    Names(Phase),
    Pixels(Band),
    Scripts,
}

impl Tab {
    /// Zero never names a tab on either service's wire.
    pub fn new(tab: u64, viewport: Viewport, documents: Counter, renders: Counter) -> Option<Self> {
        (tab != 0).then(|| Self {
            context: Context {
                tab,
                viewport,
                renders,
                scripts: false,
            },
            documents,
            history: History::default(),
            page: None,
            kept: Vec::new(),
            search_allowed: false,
            load: None,
            offer: None,
            closed: false,
            behind: false,
        })
    }

    pub fn id(&self) -> u64 {
        self.context.tab
    }

    /// Only a shell whose package has the script worker turns this on.
    pub fn run_scripts(&mut self, on: bool) {
        self.context.scripts = on;
    }

    pub fn address(&self) -> Option<&Url> {
        self.history.address()
    }

    /// Origin and path of the provisional destination, to be shown apart
    /// from the committed address.
    pub fn pending(&self) -> Option<String> {
        self.load.as_ref().map(|load| label(&load.plan.entry.url))
    }

    pub fn can_go_back(&self) -> bool {
        self.history.back().is_some()
    }

    pub fn can_go_forward(&self) -> bool {
        self.history.forward().is_some()
    }

    pub(crate) fn broker_role(&self, ticket: Ticket) -> Option<crate::load::BrokerRole> {
        self.load.as_ref()?.broker_role(ticket)
    }

    pub fn awaiting(&self, ticket: Ticket) -> Option<Awaiting> {
        if self.page.as_ref().is_some_and(|page| page.pressing(ticket)) {
            return Some(Awaiting::Scripts);
        }
        let page = self.page.as_ref().and_then(|page| page.running(ticket));
        page.map(Awaiting::Pixels).or_else(|| {
            let load = self.load.as_ref()?;
            if load.scripting(ticket) {
                return Some(Awaiting::Scripts);
            }
            let names = load.gather().and_then(|gather| gather.names(ticket));
            names
                .map(Awaiting::Names)
                .or_else(|| load.running(ticket).map(Awaiting::Pixels))
        })
    }

    /// Never blocks and never fails. A stale or impossible event returns no
    /// effects and changes nothing.
    pub fn handle(&mut self, event: Event) -> Vec<Effect> {
        let mut out = vec![];
        if self.closed {
            return out;
        }
        match event {
            Event::Navigate { address } => {
                let url = Url::parse_web(&address).map_err(|_| None);
                self.submit(url, &mut out);
            }
            Event::Activate {
                document,
                operation,
                x,
                y,
            } => self.activate(document, operation, (x, y), &mut out),
            Event::Search { ticket, x, y, text } => self.search(ticket, x, y, &text, &mut out),
            Event::Back => self.travel(self.history.back(), &mut out),
            Event::Forward => self.travel(self.history.forward(), &mut out),
            Event::Reload => self.travel(self.reload(), &mut out),
            Event::Retry { offer } => {
                if self.offer.as_ref().is_some_and(|(id, _)| *id == offer) {
                    let plan = self.offer.take().map(|(_, plan)| plan);
                    self.travel(plan, &mut out);
                }
            }
            Event::Stop => self.retire(&mut out),
            Event::Close => {
                self.retire(&mut out);
                let page = self.page.take().map(|page| page.document());
                out.extend(page.map(|document| Effect::Cancel { document }));
                self.forget(&mut out);
                // The address for Reload may contain a query. Release it
                // on Close even if the host retains the session for late replies.
                self.history = History::default();
                self.closed = true;
            }
            Event::Resize(viewport) => self.resize(viewport, &mut out),
            Event::Pan {
                document,
                delta,
                offset,
            } => {
                if let Some(page) = self.page.as_mut().filter(|p| p.document() == document) {
                    page.pan(delta);
                    out.extend(page.scroll_to(offset));
                    self.paint(&mut out);
                }
            }
            Event::Scroll { document, offset } => {
                let page = self.page.as_mut().filter(|p| p.document() == document);
                if let Some(page) = page {
                    out.extend(page.scroll_to(offset));
                    self.paint(&mut out);
                }
            }
            Event::Broker { ticket, result } => self.advance(&mut out, |load, context, out| {
                load.broker(ticket, result, context, out)
            }),
            Event::Scanned { ticket, result } => self.advance(&mut out, |load, context, out| {
                load.scanned(ticket, result, context, out)
            }),
            Event::Scripted { ticket, result }
                if self.page.as_ref().is_some_and(|page| page.pressing(ticket)) =>
            {
                // Whatever went wrong, the page stays as it is.
                let page = self.page.as_mut();
                if page.is_some_and(|page| page.pressed(result.ok())) {
                    self.paint(&mut out);
                }
            }
            Event::Scripted { ticket, result } => self.advance(&mut out, |load, context, out| {
                load.scripted(ticket, result, context, out)
            }),
            Event::Painted { ticket, result } => self.painted(ticket, result, &mut out),
        }
        // However the load ended, the page on screen now needs this view.
        if self.behind && self.load.is_none() && !self.closed {
            self.fit(&mut out);
        }
        out
    }
}
