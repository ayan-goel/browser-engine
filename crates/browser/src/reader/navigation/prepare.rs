use super::{Reader, Ticket};
use crate::reader::{Assets, Document, Measure, Page, Scene, document_title, html};
use std::sync::Weak;

/// One transferable job. History and the committed document stay on the owner.
pub(crate) struct Load {
    pub(super) id: Ticket,
    pub(super) active: Weak<()>,
    pub(super) page: Option<Page>,
    pub(super) width: f64,
    #[cfg(test)]
    pub(super) parses: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

struct Replacement {
    doc: Document,
    assets: Assets,
    scene: Scene,
    title: String,
    width: f64,
}

pub(crate) struct Completion {
    id: Ticket,
    replacement: Result<Option<Replacement>, html::ParseError>,
}

impl Load {
    pub(crate) fn ticket(&self) -> Ticket {
        self.id
    }

    /// Use a worker-local measurement callback equivalent to the owner's.
    /// Cancellation can race work already in progress, so commit checks again.
    pub(crate) fn prepare(self, measure: Measure<'_>) -> Option<Completion> {
        if self.active.strong_count() == 0 {
            return None;
        }
        let id = self.ticket();
        let replacement = self.page.map(|page| {
            #[cfg(test)]
            self.parses
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let doc = html::parse([page.html], None)?;
            let assets = Assets::prepare(&page, &doc, self.width);
            let scene = assets.render(&doc, self.width, measure);
            Ok(Replacement {
                title: document_title(&doc),
                doc,
                assets,
                scene,
                width: self.width,
            })
        });
        Some(Completion {
            id,
            replacement: replacement.transpose(),
        })
    }
}

impl Reader {
    pub(crate) fn commit(&mut self, result: Completion, measure: Measure<'_>) -> bool {
        // INVARIANT: Only this tab's current hop may consume the history plan.
        // Even error reporting and a resize reflow must wait for this check.
        let Some(slot) = self.retire(result.id) else {
            return false;
        };
        let replacement = match result.replacement {
            Ok(replacement) => replacement,
            Err(reason) => {
                self.error = Some(reason.to_string());
                return false;
            }
        };
        if let Some(mut next) = replacement {
            // Resize and zoom can proceed while the old page is visible. Reuse
            // decoded inputs but never publish geometry for an obsolete width.
            let width = self.viewport.width();
            if next.width != width {
                next.scene = next
                    .assets
                    .reflow(&slot.nav.entry.page, &next.doc, width, measure);
            }
            self.doc = next.doc;
            self.assets = next.assets;
            self.title = next.title;
            self.scene = next.scene;
        }
        let nav = slot.nav;
        let y = if nav.restoring() && slot.id.hop == 0 {
            nav.entry.scroll
        } else if nav.reloading() && slot.id.hop == 0 {
            self.history.current.scroll
        } else {
            match nav.entry.page.url.fragment() {
                None | Some("top" | "") => 0.,
                Some(id) => self.scene.anchors.get(id).copied().unwrap_or_default(),
            }
        };
        self.history.commit(nav, y);
        self.scroll_to(y);
        self.focus = None;
        self.error = None;
        #[cfg(any(test, feature = "navigation-probe"))]
        {
            self.commits += 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_failure_preserves_the_commit_and_a_stale_error_stays_silent() {
        let measure: Measure<'_> = &|_, _| panic!("A rejected document must not reach layout.");
        for stop in [false, true] {
            let mut reader = Reader::new().unwrap();
            let home = reader.document();
            let id = reader
                .begin(home, "open:guide.html", 0., 0., measure)
                .unwrap();
            let mut job = reader.dispatch(id, None).unwrap();
            // Exercise a real parser failure without adding a destination or
            // accepting external bytes through the production job interface.
            job.page.as_mut().unwrap().html = &[b'x'; (1 << 20) + 1];
            let result = job.prepare(measure).unwrap();
            if stop {
                assert!(reader.cancel(id));
            }
            assert!(!reader.commit(result, measure));
            assert_eq!(reader.snapshot().error.is_none(), stop);
            assert_eq!(reader.document(), home);
            assert!(!reader.snapshot().can_back);
            assert_eq!(reader.pending(), None);
        }
    }
}
