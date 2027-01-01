//! The guarantees of ADR 095, checked after every event in every order.
use protocol::Phase;
use resources::Subresource;
use session::{Band, Effect, Event, Frame, Tab, View, Viewport};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Document {
    cancelled: bool,
    committed: bool,
    /// Covered by a later page that Back can uncover again.
    kept: bool,
    halted: bool,
    /// Names from this document's own scans that no fetch has used.
    admitted: Vec<(bool, String)>,
    running: BTreeSet<(bool, u64)>,
    frames: BTreeMap<u64, Band>,
}

pub struct Rules {
    viewport: Viewport,
    documents: BTreeMap<u64, Document>,
    page: Option<u64>,
    view: Option<View>,
    renders: u64,
    /// Only a person's action may open a document.
    asked: bool,
    before: (Option<String>, bool, bool),
}

fn history(tab: &Tab) -> (Option<String>, bool, bool) {
    let address = tab.address().map(|url| url.as_str().to_owned());
    (address, tab.can_go_back(), tab.can_go_forward())
}

impl Rules {
    pub fn new(viewport: Viewport) -> Self {
        Self {
            viewport,
            documents: BTreeMap::new(),
            page: None,
            view: None,
            renders: 0,
            asked: false,
            before: (None, false, false),
        }
    }

    pub fn live(&self, document: u64) -> bool {
        self.documents.get(&document).is_some_and(|d| !d.cancelled)
    }

    pub fn page(&self) -> Option<u64> {
        self.page
    }

    pub fn view(&self) -> Option<View> {
        self.view
    }

    pub fn frames(&self) -> Vec<(u64, Band)> {
        let page = self.page.and_then(|page| self.documents.get(&page));
        page.map_or(vec![], |page| {
            page.frames.iter().map(|(k, v)| (*k, *v)).collect()
        })
    }

    pub fn admit(&mut self, document: u64, phase: Phase, names: &[String]) {
        let style = phase == Phase::Sheets;
        let admitted = &mut self.documents.get_mut(&document).unwrap().admitted;
        admitted.extend(names.iter().map(|name| (style, name.clone())));
    }

    pub fn before(&mut self, tab: &Tab, event: &Event) {
        self.before = history(tab);
        let (ticket, broker) = match event {
            Event::Broker { ticket, .. } => (Some(ticket), true),
            Event::Scanned { ticket, .. }
            | Event::Scripted { ticket, .. }
            | Event::Painted { ticket, .. } => (Some(ticket), false),
            _ => (None, false),
        };
        self.asked = ticket.is_none();
        if let Some(ticket) = ticket {
            let document = self.documents.get_mut(&ticket.document).unwrap();
            document.running.remove(&(broker, ticket.operation));
        }
        match event {
            Event::Resize(viewport) => self.viewport = *viewport,
            Event::Scroll { document, offset } if self.page == Some(*document) => {
                // Mirror the clamp. The view comes back only with a frame.
                if let Some(view) = &mut self.view {
                    view.scroll = *offset;
                }
            }
            _ => {}
        }
    }

    pub fn after(&mut self, tab: &Tab, effects: &[Effect]) {
        for effect in effects {
            self.effect(effect);
        }
        let failed = effects.iter().any(|e| matches!(e, Effect::Fail { .. }));
        if failed {
            assert_eq!(history(tab), self.before, "a failure moved history");
        }
        let open = self.documents.values().filter(|d| !d.cancelled);
        let (kept, live): (Vec<_>, Vec<_>) = open.partition(|d| d.kept);
        assert!(kept.len() <= 6, "covered pages accumulate");
        assert!(
            kept.iter()
                .all(|d| d.frames.is_empty() && d.running.is_empty())
        );
        let committed = live.iter().filter(|d| d.committed).count();
        assert_eq!(committed, usize::from(self.page.is_some()));
        assert_eq!(live.len() - committed, usize::from(tab.pending().is_some()));
        for document in &live {
            assert!(document.running.len() <= 1, "parallel work for a document");
            // INVARIANT: a pending load always waits for exactly one reply.
            assert!(
                document.committed || document.running.len() == 1,
                "a load is stranded"
            );
            assert!(document.frames.len() <= 4, "frames accumulate");
        }
        self.covered();
    }

    fn live_mut(&mut self, document: u64) -> &mut Document {
        let entry = self.documents.get_mut(&document).expect("never opened");
        assert!(!entry.cancelled, "work for a retired document");
        entry
    }

    fn effect(&mut self, effect: &Effect) {
        match effect {
            Effect::Open { ticket, .. } => {
                assert!(self.asked, "a reply opened a document");
                let last = self.documents.keys().next_back();
                assert!(last.is_none_or(|last| *last < ticket.document));
                assert_eq!(ticket.operation, 1);
                let mut document = Document::default();
                document.running.insert((true, 1));
                self.documents.insert(ticket.document, document);
            }
            Effect::Scan { ticket, .. }
            | Effect::Script { ticket, .. }
            | Effect::Raster { ticket, .. } => {
                assert!(self.renders < ticket.operation, "an operation went back");
                self.renders = ticket.operation;
                let asked = self.asked;
                let document = self.live_mut(ticket.document);
                assert!(!document.halted, "work after a renderer failure");
                // Going back uncovers it. Only a person can ask for that.
                assert!(asked || !document.kept, "a reply uncovered a page");
                document.kept = false;
                document.running.insert((false, ticket.operation));
            }
            Effect::Fetch {
                ticket,
                role,
                name,
                later,
            } => {
                let style = *role == Subresource::Style;
                let wanted = (style, name.clone());
                let document = self.live_mut(ticket.document);
                // Nothing may be announced that a scan did not name.
                for name in later {
                    let named = (style, name.clone());
                    assert!(document.admitted.contains(&named) && *name != wanted.1);
                }
                let index = document.admitted.iter().position(|n| *n == wanted);
                document
                    .admitted
                    .remove(index.expect("fetch outside the manifest"));
                document.running.insert((true, ticket.operation));
            }
            Effect::Commit {
                document,
                view,
                frame,
                ..
            } => {
                let entry = self.live_mut(*document);
                assert!(!entry.committed, "a second commit");
                entry.committed = true;
                let old = self.page.replace(*document);
                // The old page is released by the cancel that follows, or it
                // stays without any frame.
                if let Some(old) = old {
                    let old = self.documents.get_mut(&old).unwrap();
                    (old.committed, old.kept) = (false, true);
                }
                self.publish(*document, *view, frame);
            }
            Effect::Show {
                document,
                view,
                frame,
            } => {
                assert_eq!(self.page, Some(*document));
                self.publish(*document, *view, frame);
            }
            Effect::Discard {
                document,
                operation,
            } => {
                let frame = self.live_mut(*document).frames.remove(operation);
                assert!(frame.is_some(), "discarded an unknown frame");
            }
            Effect::Move { document, view, .. } => {
                assert_eq!(self.page, Some(*document));
                self.view = Some(*view);
            }
            Effect::Omit { document, .. } => drop(self.live_mut(*document)),
            Effect::Cancel { document } => {
                self.live_mut(*document).cancelled = true;
                if self.page == Some(*document) {
                    self.page = None;
                }
            }
            Effect::Fail { document, .. } => {
                let entry = document.and_then(|d| self.documents.get_mut(&d));
                if let Some(entry) = entry {
                    // A failed load is cancelled. A failed page stays.
                    assert_eq!(entry.cancelled, !entry.committed);
                    entry.halted = true;
                }
            }
        }
    }

    fn publish(&mut self, document: u64, view: View, frame: &Frame) {
        let band = frame.band;
        assert!(self.current(&band), "an obsolete size was shown");
        let height = u32::from(band.viewport.height());
        assert!(band.offset < view.scroll + height && view.scroll < band.offset + height);
        self.view = Some(view);
        let frames = &mut self.live_mut(document).frames;
        assert!(frames.insert(frame.operation, band).is_none());
    }

    /// A frame at the view's own size, or a taller one of the same width while
    /// another page loads. Its notice shortens the view for that time only.
    fn current(&self, band: &Band) -> bool {
        let (frame, view) = (band.viewport, self.viewport);
        let loading = || {
            let mut documents = self.documents.values();
            documents.any(|d| !d.committed && !d.kept && !d.cancelled)
        };
        frame == view
            || (frame.width(), frame.scale()) == (view.width(), view.scale())
                && frame.height() >= view.height()
                && loading()
    }

    /// With nothing left to paint, every visible row has a current frame.
    fn covered(&self) {
        let Some(page) = self.page.map(|page| &self.documents[&page]) else {
            return;
        };
        if page.halted || !page.running.is_empty() {
            return;
        }
        let extent = super::extent(self.viewport.width());
        let height = u32::from(self.viewport.height());
        let top = self.view.unwrap().scroll.min(extent.saturating_sub(height));
        for row in top..(top + height).min(extent) {
            let covers = |band: &Band| {
                let end = band.offset + u32::from(band.viewport.height());
                self.current(band) && (band.offset..end).contains(&row)
            };
            assert!(page.frames.values().any(covers), "row {row} is blank");
        }
    }
}
