//! Cross axis placement. A line's height and baseline are unknown until
//! every item has been formatted, so items that may move keep their own
//! scenes with a zero origin. Ordinary rows never enter this path.
use super::*;
use crate::css::{Flex, Wrap};

pub(in crate::styled) struct Layer {
    pub scene: Scene,
    pub height: f64,
    // Extent of the formatted content, ignoring a declared height.
    pub content: f64,
    // Distance from the outer top edge to the first line, if any.
    first: Option<f64>,
}

#[derive(Default)]
pub(in crate::styled) struct Aside {
    outer: Scene,
    pub layers: Vec<Layer>,
    // Items to format a second time, once every height is final.
    pub(super) again: Option<Vec<again::Again>>,
    /// The layer that the open second pass replaces.
    pub(super) target: Option<usize>,
}

impl ItemBox<'_> {
    pub fn stretches(&self) -> bool {
        matches!(self.align, Align::Normal | Align::Stretch) && self.cross_autos() == (false, false)
    }

    pub fn offset(&self, free: f64, baseline: f64, flipped: bool) -> f64 {
        shift(self.align, self.cross_autos(), free, baseline, flipped)
    }

    pub fn on_baseline(&self) -> bool {
        self.align == Align::Baseline && self.cross_autos() == (false, false)
    }
}

/// Offset of an outer box within its slot. Automatic margins win over
/// alignment but only absorb positive space.
pub(in crate::styled) fn shift(
    align: Align,
    autos: (bool, bool),
    free: f64,
    baseline: f64,
    flipped: bool,
) -> f64 {
    // Reversed wrapping swaps the flex-relative edges of each line.
    let (start, end) = if flipped { (free, 0.) } else { (0., free) };
    match autos {
        (false, false) => match align {
            Align::Start => 0.,
            Align::End => free,
            Align::FlexEnd => end,
            Align::Center => free / 2.,
            Align::Baseline => baseline,
            _ => start,
        },
        (true, true) => free.max(0.) / 2.,
        (true, false) => free.max(0.),
        (false, true) => 0.,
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
    pub fn needed(
        items: &[ItemBox<'_>],
        style: &Flex,
        height: Option<f64>,
        limits: Bounds,
    ) -> Option<Self> {
        // An item that is alone already has the height of its line.
        let shared = height.is_none() && (items.len() > 1 || limits.min > 0.);
        // Later lines and column items depend on earlier heights.
        let depends = style.direction.vertical()
            || style.wrap != Wrap::None
            || shared && items.iter().any(ItemBox::follows);
        // A reordered line also needs the run count of each item to
        // restore its logical text sequence after placement.
        // Even with zero offset a relative item must bind its own
        // positioned descendants after stretch determines its height.
        let separate =
            |item: &ItemBox<'_>| !item.stretches() || item.edge.is_some_and(|e| e.style.relative());
        (depends || items.iter().any(separate) || order::reordered(items)).then(Self::default)
    }

    pub fn begin(&mut self, flow: &mut Flow<'_>) {
        self.outer = std::mem::take(&mut flow.scene);
    }

    pub fn collect(&mut self, item: &ItemBox<'_>, flow: &mut Flow<'_>, passes: &mut again::Passes) {
        let height = item.content_height(&flow.block, 0.);
        let layer = Layer {
            scene: std::mem::replace(&mut flow.scene, std::mem::take(&mut self.outer)),
            height,
            content: item.natural_height(&flow.block, 0.),
            first: flow.atomic.first_baseline,
        };
        match self.target.take() {
            Some(index) => {
                passes.open -= 1;
                self.layers[index] = layer;
            }
            None => self.layers.push(layer),
        }
    }
}
