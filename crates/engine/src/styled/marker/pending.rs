//! Outside markers that still wait for their item's first line.
use super::*;
use std::num::NonZeroU32;

/// Consecutive marker items of nested list items whose text has not begun.
/// A one-based position leaves zero for an absent marker, which keeps the
/// optional value in one word of every suspended line builder.
#[derive(Clone, Copy)]
pub(in crate::styled) struct Outside {
    first: NonZeroU32,
    count: u32,
}

impl Outside {
    /// The item that was just emitted.
    pub(super) fn last(items: &[Item]) -> Option<Self> {
        let first = u32::try_from(items.len()).ok().and_then(NonZeroU32::new)?;
        Some(Self { first, count: 1 })
    }

    /// Let an item's marker share a line with those of the items around it.
    /// Anything painted in between ends their wait at the content top.
    pub fn join(outer: Option<Self>, own: Option<Self>) -> Option<Self> {
        let (Some(before), Some(last)) = (outer, own) else {
            return own.or(outer);
        };
        if before.first.get().checked_add(before.count) != Some(last.first.get()) {
            return own;
        }
        let count = before.count + 1;
        Some(Self { count, ..before })
    }

    /// Forget the markers from this item index on, once their box closes.
    pub fn before(self, index: usize) -> Option<Self> {
        let kept = index.saturating_sub(self.first.get() as usize - 1);
        let count = self.count.min(u32::try_from(kept).unwrap_or(u32::MAX));
        (count > 0).then_some(Self { count, ..self })
    }

    /// Center the markers on a finished line. It can be taller than their
    /// own strut, or lie below the content top inside a first child block.
    /// Correct both paint and hits before decorations reorder the items.
    pub fn align(self, scene: &mut Scene, top: f64, height: f64) {
        let first = self.first.get() as usize - 1;
        for item in &mut scene.items[first..first + self.count as usize] {
            let Paint::Text { run, .. } = item.paint else {
                unreachable!("marker is text")
            };
            item.bounds.y = top + (height - item.bounds.height) / 2.;
            scene.runs[run].y = item.bounds.y;
        }
    }
}
