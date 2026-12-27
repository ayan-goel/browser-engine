//! Resolve physical inset distances once the containing box is known.
use super::*;
use crate::css::{Edges, Overflow};

#[derive(Clone, Copy)]
pub(super) struct Containing {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: Option<f64>,
    pub fixed: bool,
    pub clip: Option<Rect>,
}

fn intersection(first: Option<Rect>, second: Option<Rect>) -> Option<Rect> {
    match (first, second) {
        (Some(a), Some(b)) => Some(a.intersect(b)),
        _ => first.or(second),
    }
}

impl Containing {
    pub fn viewport(width: f64) -> Self {
        // Each renderer packet is a band of the document. Its height
        // must not become a different viewport basis for every band.
        Self {
            x: 0.,
            y: 0.,
            width,
            height: None,
            fixed: false,
            clip: None,
        }
    }

    pub fn nearest(self, point: &Origin) -> Self {
        let Some(region) = &point.region else {
            return self;
        };
        let Rect {
            x,
            y,
            width,
            height,
        } = region.padding;
        Self {
            x,
            y,
            width,
            height: Some(height),
            fixed: self.fixed,
            clip: intersection(self.clip, region.clip),
        }
    }

    pub fn child(self, edge: InlineBox<'_>, bounds: Rect, fixed: bool) -> Self {
        let Rect {
            x,
            y,
            width,
            height,
        } = bounds;
        let clip = (edge.style.overflow() != Overflow::Visible).then_some(bounds);
        Self {
            x,
            y,
            width,
            height: Some(height),
            fixed: self.fixed || fixed,
            clip: intersection(self.clip, clip),
        }
    }

    pub fn insets(self, style: &Computed) -> Edges<Option<f64>> {
        let edges = style.insets();
        Edges {
            top: distance(edges.top, self.height),
            bottom: distance(edges.bottom, self.height),
            left: distance(edges.left, Some(self.width)),
            right: distance(edges.right, Some(self.width)),
        }
    }
}

pub(in crate::styled) fn distance(length: Length, basis: Option<f64>) -> Option<f64> {
    // Apply the same finite displacement ceiling as relative positioning.
    const LIMIT: f64 = 16_777_216.;
    length.pixels(basis).map(|v| v.clamp(-LIMIT, LIMIT))
}

pub(in crate::styled) fn stretch(style: &Computed, parent: &Block) -> Option<f64> {
    let height = parent.height?;
    let edges = style.insets();
    let top = distance(edges.top, Some(height))?;
    let bottom = distance(edges.bottom, Some(height))?;
    let (margin, padding) = style.block_edges(parent.width);
    let border = style.border_width;
    let space = height
        - top
        - bottom
        - margin.top.unwrap_or_default()
        - margin.bottom.unwrap_or_default()
        - padding.top
        - padding.bottom
        - border.top
        - border.bottom;
    Some(
        style
            .height_range(parent.width, parent.height)
            .fit(space.max(0.)),
    )
}

pub(in crate::styled) fn clip(scene: &mut Scene, first: usize, prior: f64, clip: Rect) {
    // Clipping affects pointer regions too. Hidden overflow from the
    // overlay must not increase the document's scroll range.
    scene.height = prior;
    for item in &mut scene.items[first..] {
        item.clip = Some(item.clip.map_or(clip, |old| old.intersect(clip)));
        let visible = item.visible();
        if visible.width > 0. && visible.height > 0. {
            scene.height = scene.height.max(visible.y + visible.height);
        }
    }
}

/// Positive space between resolved insets belongs to auto margins
/// before the end inset is discarded for an overconstrained box.
pub(super) fn auto_space(spare: f64, start: Length, end: Length) -> f64 {
    match (start, end) {
        (Length::Auto, Length::Auto) => spare.max(0.) / 2.,
        (Length::Auto, _) => spare,
        _ => 0.,
    }
}
