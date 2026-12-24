//! Vertical main axis. Widths are final before formatting. Heights settle
//! afterwards from the measured content, with no second descendant pass.
use super::*;

impl ItemBox<'_> {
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

    fn settle(&mut self, content: f64, parent: &Block) {
        let basis = Some(parent.width);
        let base = match self.edge.map(|e| (e, e.style.flex().basis)) {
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
        };
        self.main.base = base.unwrap_or(content);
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
    pub(super) fn stack(&mut self, aside: align::Aside, flow: &mut Flow<'_>) {
        for (item, layer) in self.items.iter_mut().zip(&aside.layers) {
            item.settle(layer.content, &flow.block);
        }
        let style = self.parent.inherited.flex();
        let line = justify::Line {
            start: flow.block.y,
            length: flow.block.height,
            limits: self.heights,
            gap: style.row_gap(flow.block.height),
            content: style.justify,
            direction: style.direction,
        };
        flow.block.y += line.distribute(&mut self.items);
        let mut baseline = None;
        for (item, layer) in self.items.iter().zip(aside.layers) {
            let height = item.main.used;
            baseline.get_or_insert(item.start + layer.baseline(item, height));
            item.paint(&mut flow.scene, item.start, height);
            atomic::append(&mut flow.scene, layer.scene, 0., item.start);
        }
        flow.atomic.first_baseline = self.previous.or(baseline);
        flow.atomic.baseline = baseline;
    }
}
