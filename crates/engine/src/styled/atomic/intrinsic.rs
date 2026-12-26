use super::*;

#[derive(Clone, Copy, Default)]
pub(in crate::styled) struct Widths {
    pub minimum: f64,
    pub preferred: f64,
}

impl Widths {
    pub fn outer(self, edge: InlineBox<'_>) -> Self {
        // Ignore cyclic percentages until the containing width is known.
        // A definite child width replaces both intrinsic contributions.
        let edge = InlineBox { basis: 0., ..edge };
        let extra = edge.left() + edge.right();
        let width = match edge.style.intrinsic_width() {
            Some(px) => Self {
                minimum: px,
                preferred: px,
            },
            _ => self,
        };
        let limits = edge.style.width_range(None);
        Self {
            minimum: limits.fit(width.minimum) + extra,
            preferred: limits.fit(width.preferred) + extra,
        }
    }

    /// A replaced box already has its used size, including limits.
    pub fn replaced(width: f64, edge: InlineBox<'_>) -> Self {
        let edge = InlineBox { basis: 0., ..edge };
        let extra = edge.left() + edge.right();
        Self {
            minimum: limits::replaced_minimum(edge.style, width) + extra,
            preferred: width + extra,
        }
    }

    pub fn fit(self, available: f64) -> f64 {
        self.minimum.max(available.min(self.preferred)).max(0.)
    }

    pub fn include(&mut self, other: Self) {
        self.minimum = self.minimum.max(other.minimum);
        self.preferred = self.preferred.max(other.preferred);
    }
}

#[derive(Default)]
pub(in crate::styled) struct Probe {
    pub widths: Widths,
    pub line: f64,
    pub started: bool,
}

impl Probe {
    pub fn finish(&mut self) {
        self.widths.preferred = self.widths.preferred.max(self.line);
        self.line = 0.;
        self.started = false;
    }
}

#[derive(Default)]
pub(in crate::styled) struct Sizes {
    pub boxes: HashMap<NodeId, Widths>,
    pub blocks: Vec<Probe>,
    // Grid tracks and cells left in the document, for sizing and placement.
    pub slots: [table::Slots; 2],
    /// Second passes over stretched items so far.
    pub again: flex::Passes,
    pictures: HashMap<NodeId, Option<Picture>>,
}

impl Sizes {
    /// What a replaced element shows, or nothing for a missing picture.
    pub fn graphic(
        &mut self,
        id: NodeId,
        input: &Input<'_>,
        (name, attributes): (&str, &std::collections::BTreeMap<String, String>),
        style: &Computed,
        sizing: bool,
    ) -> Option<Graphic> {
        let bare = input.doc.quirks() != crate::html::Quirks::No;
        let natural = match name {
            // Root-relative attributes matter only once a rule overrides
            // them, and layout keeps no root size. Use the initial one.
            "svg" => Natural::drawing(attributes, style.font.size, 16.),
            "iframe" => Natural::FRAME,
            _ => {
                return self
                    .picture(id, input.picture, sizing)
                    .filter(|p| p.width > 0 && p.height > 0)
                    .map(|p| Graphic::decoded(p, bare));
            }
        };
        Some(Graphic {
            shown: picture::Shown::Blank(id),
            natural,
            bare,
        })
    }

    fn picture(
        &mut self,
        id: NodeId,
        lookup: &dyn Fn(NodeId) -> Option<Picture>,
        sizing: bool,
    ) -> Option<Picture> {
        // The resource callback can reflect image arrival. Resolve once per
        // layout so both passes see the same intrinsic size and image index.
        if sizing {
            *self.pictures.entry(id).or_insert_with(|| lookup(id))
        } else {
            self.pictures.remove(&id).unwrap_or_else(|| lookup(id))
        }
    }
}

impl Sizes {
    pub fn close_block(&mut self, probe: &mut Probe, style: &Computed) {
        let edge = InlineBox {
            style,
            link: None,
            anchor: None,
            basis: 0.,
        };
        let child = probe.widths.outer(edge);
        *probe = self.blocks.pop().expect("paired block measures");
        probe.widths.include(child);
    }
}

impl Probe {
    pub fn image(
        &mut self,
        style: &Computed,
        attrs: &std::collections::BTreeMap<String, String>,
        image: Option<Graphic>,
        measure: Measure<'_>,
    ) {
        let block = Block::viewport(0.);
        let width = picture::width(style, attrs, image, &block, Phase::Intrinsic, measure);
        let edge = InlineBox {
            style,
            link: None,
            anchor: None,
            basis: 0.,
        };
        self.widths.include(Widths::replaced(width, edge));
    }
}

impl Probe {
    pub fn table(&mut self, grid: &table::Grid<'_>) {
        self.widths.include(Widths {
            minimum: grid.nested_width(table::Probe::Min),
            preferred: grid.nested_width(table::Probe::Max),
        });
    }
}

impl Sizes {
    pub fn cell_span(
        &self,
        id: NodeId,
        edge: InlineBox<'_>,
        probe: table::Probe,
        wraps: bool,
        lines: &mut Lines<'_>,
        flow: &mut Flow<'_>,
    ) {
        let bounds = self.boxes[&id].outer(edge);
        bounds.span(Some(probe), wraps, lines, flow);
    }
}

impl Widths {
    pub fn span(
        self,
        probe: Option<table::Probe>,
        wraps: bool,
        lines: &mut Lines<'_>,
        flow: &mut Flow<'_>,
    ) {
        let width = match probe {
            Some(table::Probe::Min) => self.minimum,
            _ => self.preferred,
        };
        // Measurement discards its scene. Preserve the one-span/one-scene
        // pairing without laying out the same descendants on every pass.
        if probe.is_some() {
            flow.atomic.ready.push_back(Scene::default());
        }
        lines.atomic(
            Metrics {
                minimum: self.minimum,
                ..Metrics::new(0., 0.)
            },
            width,
            wraps,
            flow,
        );
    }
}
