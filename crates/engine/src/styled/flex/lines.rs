//! Cross axis geometry of completed lines. Stack them, then place each
//! item inside its own line.
use super::align::{Aside, Layer};
use super::*;
use crate::css::{Content, Wrap};

// One completed line. Heights include margins, borders and padding.
struct Extent {
    height: f64,
    above: f64,
    below: f64,
}

impl Cursor<'_> {
    pub(super) fn ranges(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        let mut start = 0;
        let last = (self.breaks.last() != Some(&self.items.len())).then_some(self.items.len());
        self.breaks.iter().copied().chain(last).map(move |end| {
            let range = start..end;
            start = end;
            range
        })
    }

    // Baseline items share one ascent. Their combined extent can exceed
    // the tallest individual item.
    fn extent(&self, range: Range<usize>, layers: &[Layer]) -> Extent {
        // A baseline can fall outside a box with a short line height, so
        // either side may be negative.
        let (mut above, mut below) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        let mut height = 0_f64;
        for (item, layer) in self.items[range.clone()].iter().zip(&layers[range]) {
            let outer = layer.height + item.vertical();
            if item.on_baseline() {
                let ascent = layer.baseline(item, layer.height);
                above = above.max(ascent);
                below = below.max(outer - ascent);
            } else {
                height = height.max(outer);
            }
        }
        Extent {
            height: height.max(above + below),
            above,
            below,
        }
    }

    // Final line heights, the container's height and what neither fills.
    fn heights(&self, layers: &[Layer], block: &Block) -> (Vec<Extent>, f64, f64) {
        let style = self.parent.inherited.flex();
        let mut lines: Vec<_> = self
            .ranges()
            .map(|range| self.extent(range, layers))
            .collect();
        let gap = style.row_gap(block.height);
        let natural = gap * lines.len().saturating_sub(1) as f64
            + lines.iter().map(|line| line.height).sum::<f64>();
        let length = block.height.unwrap_or_else(|| self.heights.fit(natural));
        let mut free = length - natural;
        if style.wrap == Wrap::None {
            // The only line spans the container, even if items overflow it.
            free = 0.;
            for line in &mut lines {
                line.height = length;
            }
        } else if style.lines == Content::Normal && free > 0. {
            let share = std::mem::take(&mut free) / lines.len().max(1) as f64;
            for line in &mut lines {
                line.height += share;
            }
        }
        (lines, length, free)
    }

    /// Items of a row that must spread over the height of their line.
    pub(super) fn short(&self, layers: &[Layer], block: &Block) -> Vec<again::Again> {
        if !self.items.iter().any(|i| i.follows() && i.stretches()) {
            return Vec::new();
        }
        let (lines, ..) = self.heights(layers, block);
        let ranges = self.ranges().zip(lines);
        let rows = ranges.flat_map(|(range, line)| range.map(move |index| (index, line.height)));
        rows.filter_map(|(index, height)| {
            let item = &self.items[index];
            let height = item.stretches().then(|| item.stretched(height))?;
            item.again(index, (index, &layers[index]), height)
        })
        .collect()
    }

    pub(super) fn align(&self, aside: Aside, flow: &mut Flow<'_>) {
        let style = self.parent.inherited.flex();
        let gap = style.row_gap(flow.block.height);
        let flipped = style.wrap == Wrap::Reverse;
        let (lines, length, free) = self.heights(&aside.layers, &flow.block);
        let direction = if flipped {
            Direction::ColumnReverse
        } else {
            Direction::Column
        };
        let spacing = justify::Spacing::new(style.lines, free, lines.len(), direction);
        let mut offset = spacing.start;
        let start = flow.block.y;
        let reading = Reading::capture(&self.items, aside.layers.iter(), &flow.scene);
        let mut layers = aside.layers.into_iter();
        let mut baseline = None;
        for (range, line) in self.ranges().zip(lines) {
            let top = if flipped {
                start + length - offset - line.height
            } else {
                start + offset
            };
            let first = self.place(&self.items[range], &line, top, &mut layers, &mut flow.scene);
            // Later lines never replace the container's first baseline.
            baseline = baseline.or(first);
            offset += line.height + gap + spacing.between;
        }
        reading.restore(&mut flow.scene);
        flow.block.y += length;
        flow.atomic.first_baseline = self.previous.or(baseline);
        flow.atomic.baseline = baseline;
    }

    fn place(
        &self,
        items: &[ItemBox<'_>],
        line: &Extent,
        top: f64,
        layers: &mut impl Iterator<Item = Layer>,
        scene: &mut Scene,
    ) -> Option<f64> {
        let flipped = self.parent.inherited.flex().wrap == Wrap::Reverse;
        // The baseline group sits against the cross start edge.
        let shared = if flipped {
            line.height - line.below
        } else {
            line.above
        };
        let mut baseline: Option<(f64, bool)> = None;
        for (item, layer) in items.iter().zip(layers) {
            let height = if item.stretches() {
                item.stretched(line.height)
            } else {
                layer.height
            };
            let free = line.height - height - item.vertical();
            let ascent = layer.baseline(item, height);
            let y = top + item.offset(free, shared - ascent, flipped);
            // A baseline item represents the line. Otherwise use the first.
            if baseline.is_none_or(|(_, shared)| !shared && item.on_baseline()) {
                baseline = Some((y + ascent, item.on_baseline()));
            }
            // Reversal changes positions, not the order of overlapping layers.
            let first = scene.items.len();
            item.paint(scene, y, height);
            atomic::append(scene, layer.scene, 0., y);
            item.close(scene, first);
        }
        baseline.map(|(y, _)| y)
    }
}
