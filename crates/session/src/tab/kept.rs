#![forbid(unsafe_code)]
//! Recent pages whose bytes stay in memory, so Back and Forward draw again
//! without asking any server.
use super::Tab;
use crate::Effect;
use crate::history::{Movement, Plan};
use crate::load::Load;
use crate::surface::Surface;
use resources::Url;

const MAX_PAGES: usize = 6;
/// Packets of one tab. A page alone can hold 14 MiB.
const MAX_BYTES: usize = 48 << 20;

/// INVARIANT: The document stays open in both services while it is here, so
/// its broker receipt still vouches for every later raster. Dropping one
/// therefore always cancels it.
pub(super) struct Kept {
    url: Url,
    surface: Surface,
    search_allowed: bool,
}

impl Tab {
    /// Hold the page being left if history can lead back to it.
    pub(super) fn keep(
        &mut self,
        mut old: Surface,
        url: Option<Url>,
        search_allowed: bool,
        out: &mut Vec<Effect>,
    ) {
        match url.filter(|url| old.settled() && self.history.leads_to(url)) {
            Some(url) => {
                out.extend(old.rest());
                self.kept.push(Kept {
                    url,
                    surface: old,
                    search_allowed,
                });
            }
            // Cancelling a document releases its frames as well.
            None => out.push(cancel(&old)),
        }
        // A new branch can drop entries, and their pages go with them.
        let history = &self.history;
        let mut spare = MAX_BYTES;
        let mut count = 0;
        // The most recent pages are the likeliest to be wanted again.
        let mut held: Vec<_> = std::mem::take(&mut self.kept)
            .into_iter()
            .rev()
            .filter_map(|kept| {
                count += 1;
                let left = spare.checked_sub(kept.surface.bytes());
                if count > MAX_PAGES || left.is_none() || !history.leads_to(&kept.url) {
                    out.push(cancel(&kept.surface));
                    return None;
                }
                spare = left.unwrap_or_default();
                Some(kept)
            })
            .collect();
        held.reverse();
        self.kept = held;
        self.settle();
    }

    /// A load that already has every byte, if this movement returns to one.
    pub(super) fn recall(&mut self, plan: &Plan) -> Option<Load> {
        if !matches!(plan.movement, Movement::Back | Movement::Forward) {
            return None;
        }
        let key = plan.entry.url.document_key();
        let at = self
            .kept
            .iter()
            .rposition(|kept| kept.url.document_key() == key)?;
        let mut kept = self.kept.remove(at);
        kept.surface.resize(self.context.viewport);
        // Nothing is on screen from it yet, so there is nothing to discard.
        let none = kept.surface.scroll_to(plan.entry.scroll);
        debug_assert!(none.is_empty());
        Some(Load::recalled(
            plan.clone(),
            kept.surface,
            kept.search_allowed,
        ))
    }

    /// A submitted page leaves history together with its copy in memory.
    pub(super) fn settle(&mut self) {
        let kept = &self.kept;
        self.history.retain_submitted(|url| {
            kept.iter()
                .any(|k| k.url.document_key() == url.document_key())
        });
    }

    pub(super) fn forget(&mut self, out: &mut Vec<Effect>) {
        out.extend(self.kept.drain(..).map(|kept| cancel(&kept.surface)));
    }
}

fn cancel(surface: &Surface) -> Effect {
    Effect::Cancel {
        document: surface.document(),
    }
}
