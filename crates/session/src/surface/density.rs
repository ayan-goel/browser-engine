#![forbid(unsafe_code)]
//! Two units meet here: the caller's pixels and those of the frames, which
//! can be fewer (ADR 249).
use super::{Arrival, MAX_EXTENT, Surface};
use crate::{Reason, Scale, View, Viewport};

/// Convert whole rows between two densities, rounding down.
pub(crate) fn rows(n: u32, from: Scale, to: Scale) -> u32 {
    let n = u64::from(n) * u64::from(to.tenths()) / u64::from(from.tenths());
    n.min(MAX_EXTENT.into()) as u32
}

impl Surface {
    pub fn view(&self) -> View {
        let asked = |n| rows(n, self.viewport.scale(), self.asked);
        View {
            scroll: asked(self.scroll),
            height: asked(self.height.unwrap_or(0)),
        }
    }

    /// Frames at the old size stay on screen until one at the new size is
    /// ready. Blanking the page on every step of a resize would flash.
    pub fn resize(&mut self, viewport: Viewport) {
        self.asked = viewport.scale();
        let lower = viewport.lowered().filter(|_| self.lowered);
        self.set_viewport(lower.unwrap_or(viewport));
    }

    fn set_viewport(&mut self, viewport: Viewport) {
        self.scroll = rows(self.scroll, self.viewport.scale(), viewport.scale());
        if viewport != self.viewport {
            self.viewport = viewport;
            // Returning to a size before its frames were replaced keeps them.
            // Their extent must come back too, or the rest is never painted.
            let known = self.held.iter().find(|h| h.band.viewport == viewport);
            self.height = known.map(|held| held.frame.content_height);
            self.clamp();
        }
    }

    /// A dense frame can run out of fuel or meet a paint limit that a plain
    /// one stays inside. No ceiling moves. Try once more at one pixel per CSS
    /// pixel, and leave the shell to see the smaller frame and say so.
    pub(super) fn lower_or_halt(&mut self, reason: Reason) -> Arrival {
        match self.viewport.lowered() {
            Some(lower) if reason == Reason::Renderer && !self.lowered => {
                self.lowered = true;
                self.set_viewport(lower);
                Arrival::Obsolete
            }
            _ => self.halt(reason),
        }
    }
}
