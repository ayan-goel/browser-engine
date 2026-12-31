#![forbid(unsafe_code)]
//! What a service answers, and how a finished load replaces the page.
use super::Tab;
use crate::effect::label;
use crate::load::{Context, Load, Ready};
use crate::surface::{Arrival, Surface, rows};
use crate::{Effect, Painted, Reason, Ticket, Viewport};

impl Tab {
    pub(super) fn resize(&mut self, viewport: Viewport, out: &mut Vec<Effect>) {
        let (from, to) = (self.context.viewport.scale(), viewport.scale());
        self.context.viewport = viewport;
        if from != to {
            self.history.rescale(from, to);
            // A load or a retry keeps its own copy of the place to restore.
            let kept = self.load.as_mut().map(|load| &mut load.plan);
            for plan in kept
                .into_iter()
                .chain(self.offer.as_mut().map(|(_, plan)| plan))
            {
                plan.entry.scroll = rows(plan.entry.scroll, from, to);
            }
        }
        if let Some(surface) = self.load.as_mut().and_then(Load::surface) {
            surface.resize(viewport);
        }
        // Announcing a load makes the page a little shorter. Drawing the old
        // page again for that would delay the new one, whose scans share the
        // renderer's queue. Its frames still cover the shorter view.
        self.behind = self.load.is_some()
            && self
                .page
                .as_ref()
                .is_some_and(|page| page.covers(self.context.viewport));
        if !self.behind {
            self.fit(out);
        }
    }

    /// Bring the visible page to the current view.
    pub(super) fn fit(&mut self, out: &mut Vec<Effect>) {
        self.behind = false;
        if let Some(page) = &mut self.page {
            page.resize(self.context.viewport);
        }
        self.paint(out);
    }

    pub(super) fn paint(&mut self, out: &mut Vec<Effect>) {
        match self.page.as_mut().map(Surface::paint) {
            Some(Ok(next)) => out.extend(next),
            Some(Err(reason)) => self.page_failed(reason, out),
            None => {}
        }
    }

    pub(super) fn advance(
        &mut self,
        out: &mut Vec<Effect>,
        step: impl FnOnce(&mut Load, &Context, &mut Vec<Effect>) -> Result<(), Reason>,
    ) {
        let Some(load) = &mut self.load else { return };
        if let Err(reason) = step(load, &self.context, out) {
            self.load_failed(reason, out);
        }
    }

    pub(super) fn painted(
        &mut self,
        ticket: Ticket,
        result: Result<Painted, Reason>,
        out: &mut Vec<Effect>,
    ) {
        if self
            .page
            .as_ref()
            .is_some_and(|p| p.running(ticket).is_some())
        {
            return self.page_painted(result, out);
        }
        let Some(load) = self.load.take_if(|load| load.running(ticket).is_some()) else {
            return;
        };
        let (load, outcome) = load.painted(result, out);
        match outcome {
            Ok(Some(ready)) => {
                self.commit(&load, ready, out);
            }
            Ok(None) => self.load = Some(load),
            Err(reason) => {
                self.load = Some(load);
                self.load_failed(reason, out);
            }
        }
    }

    fn page_painted(&mut self, result: Result<Painted, Reason>, out: &mut Vec<Effect>) {
        let Some(page) = &mut self.page else { return };
        match page.arrive(result) {
            Arrival::Failed(reason) => return self.page_failed(reason, out),
            Arrival::Obsolete => {}
            Arrival::Ready { frame, .. } => {
                out.push(Effect::Show {
                    document: page.document(),
                    view: page.view(),
                    frame,
                });
                out.extend(page.prune(true));
            }
        }
        self.paint(out);
    }

    /// Address, history, frame and links change in this one step.
    fn commit(&mut self, load: &Load, ready: Ready, out: &mut Vec<Effect>) {
        self.remember();
        let document = load.document;
        let before = self.address().cloned();
        let allowed = std::mem::replace(&mut self.search_allowed, load.search_allowed);
        let mut plan = ready.plan;
        let view = ready.surface.view();
        plan.entry.scroll = view.scroll;
        out.push(Effect::Commit {
            document,
            url: plan.entry.url.clone(),
            title: ready.title,
            view,
            frame: ready.frame,
        });
        self.history.commit(plan);
        // Release the old frames only after the new page can be drawn.
        if let Some(old) = self.page.replace(ready.surface) {
            self.keep(old, before, allowed, out);
        }
        self.paint(out);
    }

    pub(super) fn load_failed(&mut self, reason: Reason, out: &mut Vec<Effect>) {
        let Some(load) = self.load.take() else { return };
        // Discard failed submissions immediately, even after a transient
        // transport failure. Only a fresh edit may submit the text again.
        let retryable = reason.retryable() && !load.plan.entry.submitted;
        let document = load.document;
        out.push(Effect::Cancel { document });
        out.push(Effect::Fail {
            document: Some(document),
            reason,
            destination: Some(label(&load.plan.entry.url)),
            retry: retryable.then_some(document),
        });
        // Keep the movement, not just the URL. Repeating a failed Back as a
        // new visit would erase the forward entries.
        self.offer = retryable.then_some((document, load.plan));
        self.settle();
    }

    /// The page stays up with the frames it has. Reload is the way out, so
    /// no retry is offered and any offer for a failed load stays valid.
    fn page_failed(&mut self, reason: Reason, out: &mut Vec<Effect>) {
        out.push(Effect::Fail {
            document: self.page.as_ref().map(Surface::document),
            reason,
            destination: self.address().map(label),
            retry: None,
        });
    }
}
