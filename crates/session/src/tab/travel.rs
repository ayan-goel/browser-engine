#![forbid(unsafe_code)]
//! What a person asks for: addresses, links and movement through history.
use super::Tab;
use crate::effect::label;
use crate::history::{History, Movement, Plan};
use crate::load::Load;
use crate::{Effect, Reason};
use resources::{Get, Url, outbound};

impl Tab {
    pub(super) fn reload(&self) -> Option<Plan> {
        let mut plan = self.history.reload()?;
        plan.entry.scroll = self.page.as_ref()?.view().scroll;
        Some(plan)
    }

    pub(super) fn activate(
        &mut self,
        document: u64,
        frame: u64,
        at: (u16, u16),
        out: &mut Vec<Effect>,
    ) {
        // INVARIANT: only a frame the person can still see supplies a link.
        // The reference resolves against the committed address, never a
        // provisional one, and carries no authority of its own.
        let page = self.page.as_ref().filter(|p| p.document() == document);
        let link = page.and_then(|page| page.link(frame, at.0, at.1));
        if let (Some(link), Some(base)) = (link, self.address()) {
            // A control hit is never a URL, even when permission is absent.
            if protocol::search_target(link).is_some() {
                return;
            }
            if let Some(place) = protocol::section_target(link) {
                return self.toggle(place, out);
            }
            if let Some(number) = protocol::press_target(link) {
                let page = self.page.as_mut();
                out.extend(page.and_then(|page| page.press(number)));
                return;
            }
            let url = base.join_web(link).map(outbound).map_err(|_| None);
            self.submit(url, out);
        }
    }

    /// Open or close a section of the visible page. Its other parts and its
    /// place in history stay, and nothing is asked of the site.
    fn toggle(&mut self, place: usize, out: &mut Vec<Effect>) {
        if self.page.as_mut().is_some_and(|page| page.toggle(place)) {
            self.paint(out);
        }
    }

    /// Even a refused address replaces the pending load. Otherwise a late
    /// success could open a page the person had already moved on from.
    pub(super) fn submit(&mut self, url: Result<Url, Option<String>>, out: &mut Vec<Effect>) {
        let checked = url.and_then(|url| match Get::public_document(url.clone()) {
            Ok(_) => Ok(url),
            Err(_) => Err(Some(label(&url))),
        });
        match checked {
            Ok(url) => self.travel(Some(History::append(url)), out),
            Err(destination) => {
                self.retire(out);
                out.push(Effect::Fail {
                    document: None,
                    reason: Reason::Address,
                    destination,
                    retry: None,
                });
            }
        }
    }

    /// An unavailable movement, such as Back on the first page, is ignored
    /// and leaves any pending load running.
    pub(super) fn travel(&mut self, plan: Option<Plan>, out: &mut Vec<Effect>) {
        let Some(plan) = plan else { return };
        self.retire(out);
        if self.stays(&plan) {
            return self.shift(plan, out);
        }
        if let Some(mut load) = self.recall(&plan) {
            let step = load.surface().map(|surface| surface.paint());
            self.load = Some(load);
            return match step {
                Some(Ok(raster)) => out.extend(raster),
                Some(Err(reason)) => self.load_failed(reason, out),
                None => {}
            };
        }
        // INVARIANT: Only a person submits words. Moving through history
        // shows their result from memory or not at all.
        if plan.entry.submitted && plan.movement != Movement::Append {
            return self.settle();
        }
        match self.documents.allocate() {
            Some(document) => {
                let (load, open) = Load::open(document, plan);
                self.load = Some(load);
                out.push(open);
            }
            None => out.push(Effect::Fail {
                document: None,
                reason: Reason::Unavailable,
                destination: Some(label(&plan.entry.url)),
                retry: None,
            }),
        }
    }

    /// Cancel the provisional load and withdraw any retry. The committed
    /// page keeps its frames and its own raster.
    pub(super) fn retire(&mut self, out: &mut Vec<Effect>) {
        self.offer = None;
        let document = self.load.take().map(|load| load.document);
        if let Some(document) = document {
            out.push(Effect::Cancel { document });
            self.settle();
        }
    }

    fn stays(&self, plan: &Plan) -> bool {
        let same = self.page.is_some()
            && self
                .address()
                .is_some_and(|url| url.document_key() == plan.entry.url.document_key());
        // Entering the same address without a fragment asks for a new copy.
        same && match plan.movement {
            Movement::Append => plan.entry.url.fragment().is_some(),
            Movement::Back | Movement::Forward => true,
            Movement::Reload => false,
        }
    }

    fn shift(&mut self, mut plan: Plan, out: &mut Vec<Effect>) {
        self.remember();
        let Some(page) = &mut self.page else { return };
        // A renderer reply has no anchor positions yet, so a new fragment
        // keeps the current scroll. Back and Forward know where they were.
        if plan.movement == Movement::Append {
            // An in-document anchor must not turn a form result into a
            // reloadable navigation.
            plan.entry.submitted = self.history.current.as_ref().is_some_and(|e| e.submitted);
            plan.entry.scroll = page.view().scroll;
        }
        let discarded = page.scroll_to(plan.entry.scroll);
        out.push(Effect::Move {
            document: page.document(),
            url: plan.entry.url.clone(),
            view: page.view(),
        });
        out.extend(discarded);
        self.history.commit(plan);
        self.paint(out);
    }

    /// Record how far the person had read before an entry leaves the view.
    pub(super) fn remember(&mut self) {
        if let (Some(page), Some(entry)) = (&self.page, &mut self.history.current) {
            entry.scroll = page.view().scroll;
        }
    }
}
