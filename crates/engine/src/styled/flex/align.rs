//! Cross axis placement. A line's height and baseline are unknown until
//! every item has been formatted, so items that may move keep their own
//! scenes with a zero origin. Ordinary rows never enter this path.
use super::*;
use crate::css::{Flex, Wrap};

pub(super) struct Layer {
    pub scene: Scene,
    pub height: f64,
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
    pub(super) fn offset(&self, free: f64, shift: f64, flipped: bool) -> f64 {
        // Reversed wrapping swaps the flex-relative edges of each line.
        let (start, end) = if flipped { (free, 0.) } else { (0., free) };
        match self.cross_autos() {
            (false, false) => match self.align {
                Align::Start => 0.,
                Align::End => free,
                Align::FlexEnd => end,
                Align::Center => free / 2.,
                Align::Baseline => shift,
                _ => start,
            },
            (true, true) => free.max(0.) / 2.,
            (true, false) => free.max(0.),
            (false, true) => 0.,
        }
    }

    pub(super) fn on_baseline(&self) -> bool {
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
    pub fn needed(items: &[ItemBox<'_>], style: &Flex) -> Option<Self> {
        // Later lines and column items depend on earlier heights.
        let depends = style.direction.vertical() || style.wrap != Wrap::None;
        (depends || !items.iter().all(ItemBox::stretches)).then(Self::default)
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
