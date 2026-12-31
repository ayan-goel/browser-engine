use super::*;
use crate::css::Transform;
use std::collections::BTreeMap;

// The traversal stack owns this only while a transformed block is open.
// A separate ID tree distinguishes descendants from earlier siblings even
// if both occupy exactly the same coordinates.
pub(super) struct Scope<'a> {
    outer: BTreeMap<String, f64>,
    first: usize,
    rect: Rect,
    transform: &'a Transform,
}

impl<'a> Scope<'a> {
    pub fn begin(scene: &mut Scene, rect: Rect, transform: &'a Transform) -> Self {
        Self {
            outer: std::mem::take(&mut scene.anchors),
            first: scene.items.len(),
            rect,
            transform,
        }
    }

    pub fn finish(self, flow: &mut Flow<'_>) {
        // Close has decorated and clipped the block. Read its final bottom
        // before the next sibling consumes margins. Never move the cursor.
        let rect = Rect {
            height: (flow.block.y - self.rect.y).max(0.),
            ..self.rect
        };
        let map = Mapping::new(rect, *self.transform);
        let scene = &mut flow.scene;
        for (id, top) in std::mem::replace(&mut scene.anchors, self.outer) {
            scene.anchors.entry(id).or_insert_with(|| map.y(top));
        }
        let border = map.bounds(rect);
        scene.height = scene.height.max(border.y + border.height);
        map.items(scene, self.first);
    }
}

/// Scale a scene of its own around the middle of its box.
pub(super) fn scale(scene: &mut Scene, rect: Rect, transform: Transform) {
    let map = Mapping::new(rect, transform.still());
    for top in scene.anchors.values_mut() {
        *top = map.y(*top);
    }
    map.items(scene, 0);
}

struct Mapping {
    sx: f64,
    sy: f64,
    dx: f64,
    dy: f64,
}

impl Mapping {
    fn new(rect: Rect, Transform { x, y }: Transform) -> Self {
        Self {
            sx: x.scale,
            sy: y.scale,
            dx: x.offset(rect.width) + (1. - x.scale) * rect.x,
            dy: y.offset(rect.height) + (1. - y.scale) * rect.y,
        }
    }

    fn items(&self, scene: &mut Scene, first: usize) {
        for item in &mut scene.items[first..] {
            item.bounds = self.bounds(item.bounds);
            item.clip = item.clip.map(|clip| self.bounds(clip));
            let visible = item.visible();
            if visible.height > 0. && visible.width > 0. {
                scene.height = scene.height.max(visible.y + visible.height);
            }
            if let Paint::Shadow { shadow, .. } = &mut item.paint {
                *shadow = shadow.scaled(self.sx, self.sy);
            }
            if let Paint::Backdrop { scale, .. } = &mut item.paint {
                *scale *= self.sx.min(self.sy) as f32;
            }
            if let Paint::FittedImage { destination, .. } = &mut item.paint {
                // The enclosing item already received the translation.
                destination.x *= self.sx as f32;
                destination.width *= self.sx as f32;
                destination.y *= self.sy as f32;
                destination.height *= self.sy as f32;
            }
            self.text(item, &mut scene.runs);
        }
    }

    fn y(&self, y: f64) -> f64 {
        self.sy * y + self.dy
    }

    fn bounds(&self, r: Rect) -> Rect {
        Rect {
            x: self.sx * r.x + self.dx,
            y: self.y(r.y),
            width: r.width * self.sx,
            height: r.height * self.sy,
        }
    }

    fn text(&self, item: &mut Item, runs: &mut [Run]) {
        // Every styled text item owns one run. The font tracks the vertical
        // scale so replay rasterizes at the final size, including zoom.
        let run = match item.paint {
            Paint::Text {
                run,
                color,
                underline,
            } => {
                if self.sx != self.sy {
                    item.paint = Paint::StretchedText {
                        run,
                        color: color.expect("styled text has a resolved color"),
                        underline,
                        stretch: self.sx / self.sy,
                    };
                }
                run
            }
            Paint::StretchedText {
                run,
                ref mut stretch,
                ..
            } => {
                *stretch *= self.sx / self.sy;
                run
            }
            _ => return,
        };
        let text = &mut runs[run];
        let b = item.bounds;
        (text.x, text.y, text.width, text.height) = (b.x, b.y, b.width, b.height);
        text.font.size *= self.sy;
        if let Some(effect) = &mut text.effect {
            effect.lines.scale(self.sy);
        }
    }
}
