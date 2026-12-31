use super::{Run, Scene};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn intersect(self, other: Self) -> Self {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        Self {
            x,
            y,
            width: ((self.x + self.width).min(other.x + other.width) - x).max(0.),
            height: ((self.y + self.height).min(other.y + other.height) - y).max(0.),
        }
    }

    pub(crate) fn inflate(self, across: f64, along: f64) -> Self {
        Self {
            x: self.x - across,
            y: self.y - along,
            width: self.width + 2. * across,
            height: self.height + 2. * along,
        }
    }

    pub(crate) fn union(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        Self {
            x,
            y,
            width: (self.x + self.width).max(other.x + other.width) - x,
            height: (self.y + self.height).max(other.y + other.height) - y,
        }
    }

    fn contains(self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

impl Run {
    pub fn bounds(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Paint {
    Rounded {
        curve: super::Curve,
        color: u32,
    },
    RoundedGradient {
        curve: super::Curve,
        line: crate::css::Linear,
    },
    Rim {
        curve: super::Curve,
        thickness: super::Curve,
        color: u32,
    },
    Gradient(crate::css::Linear),
    /// Pictures and gradients in layers. The store of the document's
    /// pictures holds them from this index on.
    Backdrop {
        first: u32,
        curve: super::Curve,
        /// Size of a CSS pixel after transforms of the box.
        scale: f32,
        /// Widths at the top, right, bottom and left.
        border: [u8; 4],
    },
    /// Ink outside the item's own bounds, which are the casting box.
    Shadow {
        curve: super::Curve,
        shadow: super::Shadow,
    },
    /// Everything up to the matching end blends as one layer.
    Group {
        alpha: u8,
    },
    GroupEnd,
    /// Where a box that others may slide beneath begins. Only an unfinished
    /// layout holds any.
    Stratum {
        node: crate::html::NodeId,
    },
    Image {
        index: usize,
    },
    /// The bitmap destination is relative to the content box. The box
    /// itself remains the clip, link and focus target after placement.
    FittedImage {
        index: u32,
        destination: super::BitmapRect,
    },
    /// A drawing or frame that keeps its place without showing anything.
    /// `Document::label` returns the text that stands for it.
    Blank {
        node: crate::html::NodeId,
    },
    Fill {
        color: u32,
    },
    /// Scale the raster columns by the remaining horizontal to vertical ratio.
    StretchedText {
        run: usize,
        stretch: f64,
        color: u32,
        underline: bool,
    },
    Text {
        run: usize,
        color: Option<u32>,
        underline: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub bounds: Rect,
    // Flatten the clip stack at emission so reverse hit testing never has to
    // reconstruct nesting or infer what the presenter actually clipped.
    pub clip: Option<Rect>,
    pub link: Option<usize>,
    pub paint: Paint,
}

impl Item {
    pub fn visible(&self) -> Rect {
        self.clip
            .map_or(self.bounds, |clip| self.bounds.intersect(clip))
    }
}

impl Scene {
    /// The caller has clipped and transformed the pointer into CSS pixels.
    pub fn hit_test(&self, x: f64, y: f64) -> Option<usize> {
        self.hit_test_scrolled(x, y, 0.)
    }

    pub(crate) fn fixed_at(&self, index: usize) -> bool {
        let fixed = self.placement.fixed();
        let at = fixed.partition_point(|range| range.end <= index);
        fixed.get(at).is_some_and(|range| range.contains(&index))
    }

    /// CSS scroll applied to this display item by both replay and input.
    /// Use the index from this scene, before filtering invisible items.
    pub fn item_scroll(&self, index: usize, scroll: f64) -> f64 {
        if scroll == 0. || self.fixed_at(index) {
            return 0.;
        }
        if let super::Placement::Layers(layers) = &self.placement {
            let at = layers.sticky.partition_point(|r| r.items.end <= index);
            if let Some(range) = layers.sticky.get(at)
                && range.items.contains(&index)
            {
                // Freeze at the inset, then resume scrolling at the parent
                // edge. Subtract only the travel left after initial placement.
                return scroll.min(range.start).max(scroll - range.travel);
            }
        }
        scroll
    }

    /// Accept a clipped viewport point and scroll offset in CSS pixels.
    pub fn hit_test_scrolled(&self, x: f64, y: f64, scroll: f64) -> Option<usize> {
        // Stop at the first visible hit, even if a non-link covers a link.
        for (index, item) in self.items.iter().enumerate().rev() {
            let row = y + self.item_scroll(index, scroll);
            if !item.paint.inert()
                && item.visible().contains(x, row)
                && (!item.paint.curved()
                    || item
                        .paint
                        .spans(item.bounds, row)
                        .iter()
                        .any(|s| s.contains(&x)))
            {
                return item.link;
            }
        }
        None
    }

    pub fn link_bounds(&self, link: usize) -> Option<Rect> {
        self.first_link_fragment(link).map(|(_, bounds)| bounds)
    }

    /// Scrolling cannot reveal a viewport-fixed target. Keep the document
    /// at its current offset when that fragment receives keyboard focus.
    pub fn link_scroll_target(&self, link: usize) -> Option<Rect> {
        let (index, bounds) = self.first_link_fragment(link)?;
        (!self.fixed_at(index)).then_some(bounds)
    }

    fn first_link_fragment(&self, link: usize) -> Option<(usize, Rect)> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.link == Some(link))
            .map(|(index, item)| (index, item.visible()))
            .find(|(_, rect)| rect.width > 0. && rect.height > 0.)
    }

    pub(super) fn emit_reader_text(&mut self) {
        // The line breaker can split or move a run until it closes the line.
        // Only publish indices after all positions are final.
        self.items
            .extend(self.runs.iter().enumerate().map(|(run, text)| Item {
                bounds: text.bounds(),
                clip: None,
                link: text.link,
                paint: Paint::Text {
                    run,
                    color: None,
                    underline: text.link.is_some(),
                },
            }));
    }
}
