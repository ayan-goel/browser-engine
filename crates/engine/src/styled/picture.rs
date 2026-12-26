//! Replaced boxes: decoded pictures, drawings and frames.
use super::*;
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
    Picture(usize),
    /// Nothing yet. The node identifies the drawing or frame.
    Blank(NodeId),
}

impl Shown {
    pub fn paint(self) -> Paint {
        match self {
            Self::Picture(index) => Paint::Image { index },
            Self::Blank(node) => Paint::Blank { node },
        }
    }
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
            shown: Shown::Picture(picture.index),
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
        None => block.dimensions(style, phase).0.unwrap_or_else(|| {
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
        None => flow.block.dimensions(style, Phase::Place),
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
                paint: graphic.shown.paint(),
            });
        }
    } else if let Some(alt) = attrs.get("alt") {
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
mod tests {
    use super::*;

    fn render(source: &str, width: f64, loaded: bool) -> Scene {
        let doc = crate::html::parse([source.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let picture = Picture {
            index: 0,
            width: 20,
            height: 10,
        };
        with_images(&doc, &styles, width, &|s, _| s.len() as f64 * 10., &|_| {
            loaded.then_some(picture)
        })
    }

    #[test]
    fn block_image_uses_parent_size_before_centering_and_collapsing_margins() {
        let source = "<body style='margin:0;line-height:40px'>\
            <div style='height:5px;margin-bottom:6px'></div>\
            <a href='next'><img id='pic' width='15' style='display:block;width:50%;\
            margin:10px auto 7px;padding:3px;border:2px solid red;background-color:white'></a>\
            <div style='margin-top:4px'>after</div>";
        for width in [320., 1024.] {
            let scene = render(source, width, true);
            let rect = Rect {
                x: width / 4.,
                y: 20.,
                width: width / 2.,
                height: width / 4.,
            };
            assert_eq!(scene.anchors["pic"], 15.);
            assert_eq!(scene.items[0].bounds.width, rect.width + 10.);
            assert_eq!(scene.items[0].paint, Paint::Fill { color: 0xffffffff });
            assert_eq!(scene.items[5].paint, Paint::Image { index: 0 });
            assert_eq!(scene.items[5].bounds, rect);
            assert_eq!(scene.hit_test(rect.x - 5., 15.), Some(0));
            assert_eq!(scene.hit_test(rect.x - 6., 15.), None);
            assert_eq!(scene.runs[0].y, rect.height + 32.);
        }
    }

    #[test]
    fn declared_block_space_survives_arrival_without_a_line_height_floor() {
        for loaded in [false, true] {
            let scene = render(
                "<body style='margin:0;line-height:40px'>\
                 <img alt='alt' width='50' height='10' style='display:block;padding:5px'>after",
                320.,
                loaded,
            );
            assert_eq!(scene.runs.last().unwrap().y, 20.);
            if loaded {
                assert_eq!(scene.items[0].bounds.height, 10.);
                assert_eq!(scene.items[0].bounds.width, 50.);
            } else {
                assert_eq!(scene.runs[0].text, "alt");
                assert_eq!((scene.runs[0].x, scene.runs[0].y), (5., 5.));
            }
        }
    }
}
