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

    /// Fold a burst of motion into the next raster. A requested column
    /// past the right edge must never accumulate invisible scroll debt.
    pub fn pan(&mut self, delta: i32) {
        let max = self.right.unwrap_or(MAX_EXTENT);
        let old = self.viewport.left.unwrap_or(0).min(max);
        let amount = rows(delta.unsigned_abs(), self.asked, self.viewport.scale());
        let next = if delta < 0 {
            old.saturating_sub(amount)
        } else {
            old.saturating_add(amount).min(max)
        };
        if next != old {
            self.viewport.left = Some(next);
        }
    }

    /// Whether the frames of this view also fill a slightly shorter one.
    pub fn covers(&self, next: Viewport) -> bool {
        self.asked == next.scale()
            && self.viewport.scale() == next.scale()
            && self.viewport.width() == next.width()
            && next.height() <= self.viewport.height()
    }

    /// Frames at the old size stay on screen until one at the new size is
    /// ready. Blanking the page on every step of a resize would flash.
    pub fn resize(&mut self, viewport: Viewport) {
        self.asked = viewport.scale();
        let lower = viewport.lowered().filter(|_| self.lowered);
        self.set_viewport(lower.unwrap_or(viewport));
    }

    fn set_viewport(&mut self, mut viewport: Viewport) {
        // Repeated layout notifications keep the current column. A real
        // resize reflows at the new width, starting from the left edge.
        if self.viewport.width() == viewport.width()
            && self.viewport.height() == viewport.height()
            && self.viewport.scale() == viewport.scale()
        {
            viewport.left = self.viewport.left;
        }
        self.scroll = rows(self.scroll, self.viewport.scale(), viewport.scale());
        if viewport != self.viewport {
            self.viewport = viewport;
            // Returning to a size before its frames were replaced keeps them.
            // Their extent must come back too, or the rest is never painted.
            let known = self.held.iter().find(|h| h.band.viewport == viewport);
            self.height = known.map(|held| held.frame.content_height);
            self.right = known.and_then(|held| held.frame.pan.map(|pan| pan.limit));
            self.clamp();
        }
    }

    /// A dense frame can run out of fuel or meet a paint limit that a plain
    /// one stays inside. No ceiling moves. Try once more at one pixel per CSS
    /// pixel, and leave the shell to see the smaller frame and say so.
    ///
    /// A page that still fails is drawn without its large pictures and then
    /// without any, so at most three times more. Its text
    /// is worth more than nothing, and pictures are the likeliest cost.
    pub(super) fn lower_or_halt(&mut self, reason: Reason) -> Arrival {
        match self.viewport.lowered() {
            Some(lower) if reason == Reason::Renderer && !self.lowered => {
                self.lowered = true;
                self.set_viewport(lower);
                Arrival::Obsolete
            }
            _ if reason == Reason::Renderer && self.packet.drop_pictures() => {
                // The page can take another shape now, as after a toggle.
                self.stale.append(&mut self.held);
                (self.height, self.right) = (None, None);
                Arrival::Obsolete
            }
            _ => self.halt(reason),
        }
    }
}
