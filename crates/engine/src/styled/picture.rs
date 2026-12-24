use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub struct Picture {
    pub index: usize,
    pub width: u32,
    pub height: u32,
}

impl Picture {
    pub(super) fn size(self, style: &Computed, block: &Block, phase: Phase) -> (f64, f64) {
        let (width, height) = block.dimensions(style, phase);
        // The decoder only publishes nonempty images. Keep fractional
        // dimensions here so zoom and reflow never compound rounding.
        let intrinsic = (f64::from(self.width), f64::from(self.height));
        let ratio = intrinsic.0 / intrinsic.1;
        let wide = phase.width_range(style, block.width);
        let tall = style.height_range(block.width, block.height);
        match (width, height) {
            (Some(w), Some(h)) => (w, h),
            (Some(w), None) => (w, tall.fit(w / ratio)),
            (None, Some(h)) => (wide.fit(h * ratio), h),
            (None, None) => limits::ratio(intrinsic, wide, tall),
        }
    }
}

/// An image without pixels reserves its declared width or its alt text.
pub(super) fn width(
    style: &Computed,
    attrs: &BTreeMap<String, String>,
    image: Option<Picture>,
    block: &Block,
    phase: Phase,
    measure: Measure<'_>,
) -> f64 {
    let width = match image {
        Some(picture) => picture.size(style, block, phase).0,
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
    image: Option<Picture>,
    link: Option<usize>,
    ordinal: Option<i64>,
    anchor: Option<&String>,
) {
    // Resolve percentages only once, before auto margins consume spare width.
    // A missing intrinsic ratio leaves the undeclared sides available to alt text.
    let dimensions = match image {
        Some(picture) => {
            let (w, h) = picture.size(style, &flow.block, Phase::Place);
            (Some(w), Some(h))
        }
        None => flow.block.dimensions(style, Phase::Place),
    };
    let (start, child) = BoxStart::open(&mut flow.block, style, &flow.scene, dimensions, true);
    if let Some(anchor) = anchor {
        flow.scene.anchors.entry(anchor.clone()).or_insert(start.y);
    }
    let parent = std::mem::replace(&mut flow.block, child);
    if let Some(number) = ordinal {
        marker::emit(flow, start.left, style, link, number);
    }
    if let Some(picture) = image {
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
                paint: Paint::Image {
                    index: picture.index,
                },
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
