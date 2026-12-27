//! Vertical main axis. Widths are final before formatting. Heights settle
//! afterwards from the measured content, and an item that fills space
//! with its own children is then formatted again.
//! An item whose limits ignore its content waits for that and formats last.
use super::*;

/// Formatting order of a column. Empty means plain source order, so other
/// containers and most columns store nothing.
#[derive(Default)]
pub(super) struct Turns {
    order: Vec<usize>,
    waiting: usize,
}

impl Turns {
    pub fn new(items: &[ItemBox<'_>], parent: &Block) -> Self {
        let waits = |&index: &usize| items[index].waits(parent);
        let count = (0..items.len()).filter(waits).count();
        if count == 0 {
            return Self::default();
        }
        let mut order: Vec<_> = (0..items.len()).collect();
        order.sort_by_key(waits);
        Self {
            waiting: items.len() - count,
            order,
        }
    }

    pub fn item(&self, turn: usize) -> usize {
        self.order.get(turn).copied().unwrap_or(turn)
    }

    /// Whether every height that depends on content is known by now.
    pub fn ready(&self, turn: usize) -> bool {
        !self.order.is_empty() && turn == self.waiting
    }
}

impl ItemBox<'_> {
    // A flexed height is definite only inside a definite column. Pictures
    // and controls size their own content, so they never wait.
    fn waits(&self, parent: &Block) -> bool {
        self.column
            && parent.height.is_some()
            && !self.replaced
            && self.edge.is_some_and(|e| !e.style.auto_min_height())
            && self.basis(parent).is_some()
    }

    // The cross size of a column item. A stretched one fills the container
    // and any other automatic width fits its content.
    pub(super) fn across(&mut self, content: Widths, declared: Option<f64>, parent: &Block) {
        let (left, right) = self.edge.map_or((0., 0.), |e| (e.left(), e.right()));
        let available = parent.width - left - right;
        let width = declared.unwrap_or_else(|| {
            if self.stretches() {
                available.max(0.)
            } else {
                content.fit(available)
            }
        });
        self.width = self.wide.fit(width);
        self.x = parent.x + left + self.offset(available - self.width, 0., false);
    }

    // The height before flexing, absent where the content decides it.
    fn basis(&self, parent: &Block) -> Option<f64> {
        let basis = Some(parent.width);
        match self.edge.map(|e| (e, e.style.flex().basis)) {
            None => None,
            // Shrinking weighs by the height before limits. Controls and
            // other natural sizes have only the used one.
            Some((edge, Basis::Auto)) => {
                let height = edge.style.height().pixels(parent.height);
                edge.style
                    .content_size(basis, (None, height))
                    .1
                    .or(self.height)
            }
            Some((_, Basis::Content)) => None,
            // A percentage of an automatic height falls back to content.
            Some((edge, Basis::Size(length))) => {
                let size = (None, length.pixels(parent.height));
                edge.style.content_size(basis, size).1
            }
        }
    }

    fn settle(&mut self, content: f64, parent: &Block) {
        self.main.base = self.basis(parent).unwrap_or(content);
        self.main.maximum = self.tall.max;
        self.main.minimum = if self.edge.is_none_or(|e| e.style.auto_min_height()) {
            let cap = self.height.unwrap_or(f64::INFINITY);
            content.min(cap).min(self.tall.max)
        } else {
            self.tall.min
        };
    }
}

impl Cursor<'_> {
    /// Flex the whole column once the remaining contents cannot change it.
    pub(super) fn flex_waiting(&mut self, block: &Block) {
        let layers = self.aside.as_ref().map_or(&[][..], |a| &a.layers);
        for turn in 0..self.items.len() {
            let index = self.turns.item(turn);
            let content = layers.get(turn).map_or(0., |layer| layer.content);
            self.items[index].settle(content, block);
        }
        self.distribute(block);
        for turn in self.turns.waiting..self.items.len() {
            let item = &mut self.items[self.turns.order[turn]];
            item.height = Some(item.main.used);
        }
    }

    fn distribute(&mut self, block: &Block) -> f64 {
        let style = self.parent.inherited.flex();
        let line = justify::Line {
            start: block.y,
            length: block.height,
            limits: self.heights,
            gap: style.row_gap(block.height),
            content: style.justify,
            direction: style.direction,
        };
        line.distribute(&mut self.items)
    }

    /// Fix every height and return the length of the column.
    pub(super) fn finish_heights(&mut self, layers: &[align::Layer], block: &Block) -> f64 {
        if self.turns.order.is_empty() {
            for (item, layer) in self.items.iter_mut().zip(layers) {
                item.settle(layer.content, block);
            }
            self.distribute(block)
        } else {
            // Waiting required a definite column, which keeps its height.
            block.height.unwrap_or_default()
        }
    }

    pub(super) fn stack(&mut self, mut aside: align::Aside, flow: &mut Flow<'_>) {
        let length = self.length.unwrap_or_default();
        if !self.turns.order.is_empty() {
            // Restore visual order after formatting definite items last.
            let turns = self.turns.order.iter();
            let mut layers: Vec<_> = turns.zip(std::mem::take(&mut aside.layers)).collect();
            layers.sort_by_key(|(index, _)| **index);
            aside.layers = layers.into_iter().map(|(_, layer)| layer).collect();
        }
        flow.block.y += length;
        let mut baseline = None;
        let reading = Reading::capture(&self.items, aside.layers.iter(), &flow.scene);
        for (item, layer) in self.items.iter().zip(aside.layers) {
            let height = item.main.used;
            baseline.get_or_insert(item.start + layer.baseline(item, height));
            let first = flow.scene.items.len();
            item.paint(&mut flow.scene, item.start, height);
            atomic::append(&mut flow.scene, layer.scene, 0., item.start);
            item.close(&mut flow.scene, first);
        }
        reading.restore(&mut flow.scene);
        flow.atomic.first_baseline = self.previous.or(baseline);
        flow.atomic.baseline = baseline;
    }
}
