//! Cut a finished block along a rectangle of its own.
use super::*;

pub(super) struct Scope<'a> {
    first: usize,
    rect: Rect,
    style: &'a Computed,
    floats: floats::Waiting,
}

impl<'a> Scope<'a> {
    pub fn open(flow: &mut Flow<'_>, rect: Rect, style: &'a Computed) -> Option<Self> {
        style.crop()?;
        Some(Self {
            // Floats of the block are cut with it, and earlier ones are not.
            floats: flow.hold_floats(),
            first: flow.scene.items.len(),
            rect,
            style,
        })
    }

    pub fn finish(self, flow: &mut Flow<'_>) {
        flow.release_floats(self.floats);
        let rect = Rect {
            height: (flow.block.y - self.rect.y).max(0.),
            ..self.rect
        };
        let Some(shown) = self.style.cropped(rect) else {
            return;
        };
        for item in &mut flow.scene.items[self.first..] {
            item.clip = Some(item.clip.map_or(shown, |old| old.intersect(shown)));
        }
    }
}
