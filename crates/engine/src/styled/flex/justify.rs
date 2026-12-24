//! Size a line and place it along the main axis, in either direction.
use super::*;
use crate::css::{Bounds, Content, Direction};

#[derive(Debug, Default, PartialEq)]
struct Spacing {
    start: f64,
    between: f64,
}

impl Spacing {
    // Offsets run from the main start edge. Distribution never overlaps
    // items. With no spare space it falls back to a start edge, while end
    // and center overflow on purpose.
    fn new(content: Content, free: f64, count: usize, direction: Direction) -> Self {
        let n = count as f64;
        // Writing-mode start is the main end of a reversed line.
        let (start, end) = if direction.reversed() {
            (free, 0.)
        } else {
            (0., free)
        };
        let (start, between) = match content {
            // Left and right only name an edge of a horizontal axis.
            Content::Right if direction.vertical() => (start, 0.),
            Content::Start | Content::Left => (start, 0.),
            Content::End | Content::Right => (end, 0.),
            Content::FlexEnd => (free, 0.),
            Content::Center => (free / 2., 0.),
            Content::Between if free > 0. && count > 1 => (0., free / (n - 1.)),
            Content::Around if free > 0. => (free / n / 2., free / n),
            Content::Evenly if free > 0. => (free / (n + 1.), free / (n + 1.)),
            // Safe centering of an overflowing line uses that same start.
            Content::Around | Content::Evenly => (start, 0.),
            Content::Normal | Content::FlexStart | Content::Between => (0., 0.),
        };
        Self { start, between }
    }
}

pub(super) struct Line {
    pub start: f64,
    // Absent for an automatic height, where items keep their base sizes.
    pub length: Option<f64>,
    // Bounds on an automatic length, such as a minimum height.
    pub limits: Bounds,
    pub gap: f64,
    pub content: Content,
    pub direction: Direction,
}

impl Line {
    /// Set each item's used size and outer start edge. Return the length.
    pub fn distribute(&self, items: &mut [ItemBox<'_>]) -> f64 {
        let gaps = self.gap * items.len().saturating_sub(1) as f64;
        let fixed = gaps + items.iter().map(ItemBox::extra).sum::<f64>();
        let natural = fixed + items.iter().map(|i| i.main.hypothetical()).sum::<f64>();
        // A limit that changes the natural length makes it definite, so a
        // taller minimum leaves space and a smaller maximum takes it.
        let limited = Some(self.limits.fit(natural)).filter(|length| *length != natural);
        let (length, mut free) = if let Some(length) = self.length.or(limited) {
            let space = length - fixed;
            line::resolve(items, space);
            let free = space - items.iter().map(|i| i.main.used).sum::<f64>();
            // Rounding after a full distribution must not nudge items.
            let exact = free.abs() <= space.abs() * 1e-12;
            (length, if exact { 0. } else { free })
        } else {
            for item in items.iter_mut() {
                item.main.used = item.main.hypothetical();
            }
            (natural, 0.)
        };
        // Automatic margins take positive space before any distribution.
        // On overflow they are zero and alignment sees the whole deficit.
        let margins = items
            .iter()
            .map(|item| {
                let (before, after) = item.main_autos();
                usize::from(before) + usize::from(after)
            })
            .sum::<usize>();
        let mut auto = 0.;
        if margins > 0 && free > 0. {
            auto = std::mem::take(&mut free) / margins as f64;
        }
        let spacing = Spacing::new(self.content, free, items.len(), self.direction);
        self.place(items, length, auto, &spacing);
        length
    }

    // Walk in source order from the main start. A reversed line only
    // subtracts from the far edge, so no caller sees reordered items.
    fn place(&self, items: &mut [ItemBox<'_>], length: f64, auto: f64, spacing: &Spacing) {
        let reversed = self.direction.reversed();
        let mut cursor = if reversed {
            self.start + length - spacing.start
        } else {
            self.start + spacing.start
        };
        for item in items {
            let (before, after) = item.main_autos();
            let margin = |present| if present { auto } else { 0. };
            let step = self.gap + spacing.between;
            if reversed {
                cursor -= margin(after) + item.extra() + item.main.used;
                item.start = cursor;
                cursor -= margin(before) + step;
            } else {
                cursor += margin(before);
                item.start = cursor;
                // Keep the original addition order for fractional sizes.
                cursor += item.extra();
                cursor += margin(after);
                cursor += item.main.used + step;
            }
        }
    }
}
