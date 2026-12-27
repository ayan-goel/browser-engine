//! Replaced boxes: decoded pictures, drawings and frames.
use super::*;
mod fit;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub struct Picture {
    pub index: usize,
    pub width: u32,
    pub height: u32,
}

/// Smaller than the paint it becomes, since every inline span stores one.
#[derive(Clone, Copy)]
pub(super) enum Shown {
    Picture(Picture),
    /// Nothing yet. The node identifies the drawing or frame.
    Blank(NodeId),
}

/// A replaced box and what it shows. Both pictures and empty graphics take
/// their size from here, so every formatter treats them alike.
#[derive(Clone, Copy)]
pub(super) struct Graphic {
    pub shown: Shown,
    pub natural: Natural,
    /// Quirk: a line of graphics alone is no taller than they are.
    pub bare: bool,
}

impl Graphic {
    pub fn decoded(picture: Picture, bare: bool) -> Self {
        // The decoder only publishes nonempty images. Keep fractional
        // dimensions here so zoom and reflow never compound rounding.
        let (width, height) = (f64::from(picture.width), f64::from(picture.height));
        Self {
            shown: Shown::Picture(picture),
            natural: Natural {
                width: Some(width),
                height: Some(height),
                ratio: Some(width / height),
            },
            bare,
        }
    }

    pub fn size(self, style: &Computed, block: &Block, phase: Phase) -> (f64, f64) {
        let (width, height) = block.dimensions(style, phase);
        let wide = phase.width_range(style, block.width);
        let tall = style.height_range(block.width, block.height);
        if let Some(ratio) =
            aspect::Ratio::for_box(style, block.width, self.natural.ratio.is_some())
        {
            return ratio.size((width, height), wide, tall, || self.natural.size().0);
        }
        match (width, height) {
            (Some(w), Some(h)) => (w, h),
            (Some(w), None) => (w, tall.fit(self.natural.height_at(w))),
            (None, Some(h)) => (wide.fit(self.natural.width_at(h)), h),
            (None, None) => {
                let mut size = self.natural.size();
                if self.natural.fills() && phase == Phase::Place {
                    // CSS 2.2 §10.3.2: a shape without a size takes the
                    // available width. Sizing passes have none to offer.
                    let edge = InlineBox {
                        style,
                        link: None,
                        anchor: None,
                        basis: block.width,
                    };
                    let width = (block.width - edge.left() - edge.right()).max(0.);
                    size = (width, self.natural.height_at(width));
                }
                if self.natural.ratio.is_some() && size.0 > 0. && size.1 > 0. {
                    limits::ratio(size, wide, tall)
                } else {
                    (wide.fit(size.0), tall.fit(size.1))
                }
            }
        }
    }
}

/// Elements that are one box whatever they contain.
pub(super) fn replaced(name: &str) -> bool {
    matches!(name, "img" | "svg" | "iframe")
}

/// The sides known before any pixels arrive. HTML gives an image the shape
/// of its size attributes, so one side is enough to reserve its place.
pub(super) fn reserved(
    block: &Block,
    style: &Computed,
    attrs: &BTreeMap<String, String>,
    phase: Phase,
) -> (Option<f64>, Option<f64>) {
    let sides = block.dimensions(style, phase);
    if sides.0.is_some() == sides.1.is_some() {
        return sides;
    }
    if let Some(ratio) = aspect::Ratio::for_box(style, block.width, false) {
        let wide = phase.width_range(style, block.width);
        let tall = style.height_range(block.width, block.height);
        let (w, h) = ratio.size(sides, wide, tall, || 0.);
        return (Some(w), Some(h));
    }
    if style.aspect() != crate::css::Aspect::Hint {
        return sides;
    }
    let Some(natural) = Natural::attributes(attrs) else {
        return sides;
    };
    let tall = style.height_range(block.width, block.height);
    let wide = phase.width_range(style, block.width);
    let height = |w| tall.fit(natural.height_at(w));
    let width = |h| wide.fit(natural.width_at(h));
    (
        sides.0.or_else(|| sides.1.map(width)),
        sides.1.or_else(|| sides.0.map(height)),
    )
}

/// An image without pixels reserves its declared width or its alt text.
pub(super) fn width(
    style: &Computed,
    attrs: &BTreeMap<String, String>,
    image: Option<Graphic>,
    block: &Block,
    phase: Phase,
    measure: Measure<'_>,
) -> f64 {
    let width = match image {
        Some(graphic) => graphic.size(style, block, phase).0,
        None => reserved(block, style, attrs, phase).0.unwrap_or_else(|| {
            let text = attrs
                .get("alt")
                .map_or(0., |s| style.text_width(s, measure));
            phase.width_range(style, block.width).fit(text)
        }),
    };
    phase.replaced(style, width)
}

pub(super) fn block(
    flow: &mut Flow<'_>,
    style: &Computed,
    attrs: &BTreeMap<String, String>,
    image: Option<Graphic>,
    (link, ordinal, anchor): (Option<usize>, Option<i64>, Option<&String>),
    share: f64,
) {
    // Resolve percentages only once, before auto margins consume spare width.
    // A missing intrinsic ratio leaves the undeclared sides available to alt text.
    let mut dimensions = match image {
        Some(graphic) => {
            let (w, h) = graphic.size(style, &flow.block, Phase::Place);
            (Some(w), Some(h))
        }
        None => reserved(&flow.block, style, attrs, Phase::Place),
    };
    // Alternative text without a declared size fills the line it is given.
    let known = (
        dimensions.0.unwrap_or_default(),
        dimensions.1.unwrap_or(f64::INFINITY),
    );
    let room = flow.beside_replaced(style, known.0, known.1);
    if room.narrows() && dimensions.0.is_none() {
        dimensions.0 = Some(room.fill(style, flow.block.width));
    }
    let (mut start, mut child) = BoxStart::open(
        &mut flow.block,
        style,
        &flow.scene,
        dimensions,
        boxes::Ahead::Separate,
    );
    start.pass(&mut child, &flow.block, style, &room);
    if !room.narrows() {
        start.share_spare(&mut child, &flow.block, style, share);
    }
    if let Some(anchor) = anchor {
        flow.scene.anchors.entry(anchor.clone()).or_insert(start.y);
    }
    let parent = std::mem::replace(&mut flow.block, child);
    if let Some(number) = ordinal {
        marker::emit(flow, start.left, style, link, number);
    }
    if let Some(graphic) = image {
        let bounds = Rect {
            x: flow.block.x,
            y: flow.block.y,
            width: flow.block.width,
            height: flow.block.height.unwrap_or_default(),
        };
        if bounds.width > 0. && bounds.height > 0. && !style.hidden() {
            flow.scene.items.push(Item {
                bounds,
                clip: None,
                link,
                paint: graphic.shown.paint(style, bounds),
            });
        }
    } else {
        // A reserved, linked image keeps its target before decoding even
        // if the author supplied no alternative text.
        if let Some(height) = flow.block.height
            && !style.hidden()
            && style.aspect() != crate::css::Aspect::Hint
        {
            let bounds = Rect {
                x: flow.block.x,
                y: flow.block.y,
                width: flow.block.width,
                height,
            };
            boxes::fill(&mut flow.scene, bounds, 0, link);
        }
        let alt = attrs.get("alt").map_or("", String::as_str);
        let mut lines = Lines::for_block(style);
        lines.text(alt, Inline::new(style, link), style.white_space(), flow);
        lines.finish(flow, None);
    }
    let child = std::mem::replace(&mut flow.block, parent);
    start.close(child, &mut flow.block, style, &mut flow.scene, link);
    group::close(&mut flow.scene, start.first, style);
    flow.resume_floats(room.outer);
}

#[cfg(test)]
mod tests;
