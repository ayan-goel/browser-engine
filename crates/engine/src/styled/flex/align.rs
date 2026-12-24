//! Cross axis placement. A line's height and baseline are unknown until
//! every item has been formatted, so items that may move keep their own
//! scenes with a zero origin. Ordinary rows never enter this path.
use super::*;

pub(super) struct Layer {
    pub scene: Scene,
    height: f64,
    // Extent of the formatted content, ignoring a declared height.
    pub content: f64,
    // Distance from the outer top edge to the first line, if any.
    first: Option<f64>,
}

#[derive(Default)]
pub(super) struct Aside {
    outer: Scene,
    pub layers: Vec<Layer>,
}

impl ItemBox<'_> {
    pub(super) fn stretches(&self) -> bool {
        matches!(self.align, Align::Normal | Align::Stretch) && self.cross_autos() == (false, false)
    }

    // Automatic margins win over alignment but only absorb positive space.
    pub(super) fn offset(&self, free: f64, shift: f64) -> f64 {
        match self.cross_autos() {
            (false, false) => match self.align {
                Align::End | Align::FlexEnd => free,
                Align::Center => free / 2.,
                Align::Baseline => shift,
                _ => 0.,
            },
            (true, true) => free.max(0.) / 2.,
            (true, false) => free.max(0.),
            (false, true) => 0.,
        }
    }

    fn on_baseline(&self) -> bool {
        self.align == Align::Baseline && self.cross_autos() == (false, false)
    }
}

impl Layer {
    // A box without a line aligns by its bottom border edge.
    pub fn baseline(&self, item: &ItemBox<'_>, height: f64) -> f64 {
        self.first
            .unwrap_or_else(|| height + item.vertical() - item.margin().bottom)
    }
}

impl Aside {
    pub fn needed(items: &[ItemBox<'_>], direction: Direction) -> Option<Self> {
        // A column cannot place its second item before sizing the first.
        (direction.vertical() || !items.iter().all(ItemBox::stretches)).then(Self::default)
    }

    pub fn begin(&mut self, flow: &mut Flow<'_>) {
        self.outer = std::mem::take(&mut flow.scene);
    }

    pub fn collect(&mut self, item: &ItemBox<'_>, flow: &mut Flow<'_>) {
        let height = item.content_height(&flow.block, 0.);
        self.layers.push(Layer {
            scene: std::mem::replace(&mut flow.scene, std::mem::take(&mut self.outer)),
            height,
            content: item.natural_height(&flow.block, 0.),
            first: flow.atomic.first_baseline,
        });
    }
}

impl Cursor<'_> {
    pub(super) fn align(&self, aside: Aside, flow: &mut Flow<'_>) {
        // Baseline items share one ascent. Their combined extent can exceed
        // the tallest individual item.
        let (mut natural, mut above, mut below) = (0_f64, 0_f64, 0_f64);
        for (item, layer) in self.items.iter().zip(&aside.layers) {
            let outer = layer.height + item.vertical();
            if item.on_baseline() {
                let ascent = layer.baseline(item, layer.height);
                above = above.max(ascent);
                below = below.max(outer - ascent);
            } else {
                natural = natural.max(outer);
            }
        }
        let line = flow
            .block
            .height
            .unwrap_or_else(|| self.heights.fit(natural.max(above + below)));
        let top = flow.block.y;
        flow.block.y += line;
        let mut baseline: Option<(f64, bool)> = None;
        for (item, layer) in self.items.iter().zip(aside.layers) {
            let height = if item.stretches() {
                item.stretched(line)
            } else {
                layer.height
            };
            let free = line - height - item.vertical();
            let ascent = layer.baseline(item, height);
            let y = top + item.offset(free, above - ascent);
            // A baseline item represents the line. Otherwise use the first.
            if baseline.is_none_or(|(_, shared)| !shared && item.on_baseline()) {
                baseline = Some((y + ascent, item.on_baseline()));
            }
            // Append in source order, so overlap, links and text order never
            // depend on where alignment moved a box.
            item.paint(&mut flow.scene, y, height);
            atomic::append(&mut flow.scene, layer.scene, 0., y);
        }
        let baseline = baseline.map(|(y, _)| y);
        flow.atomic.first_baseline = self.previous.or(baseline);
        flow.atomic.baseline = baseline;
    }
}
