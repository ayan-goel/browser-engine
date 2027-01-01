use super::*;
use crate::css::Hug;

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
            _ => match edge.style.hug() {
                Some(Hug::Narrowest) => Self {
                    preferred: self.minimum,
                    ..self
                },
                Some(Hug::Widest) => Self {
                    minimum: self.preferred,
                    ..self
                },
                _ => self,
            },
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
    /// Outer widths of the floats that can stand beside this line.
    floats: f64,
}

impl Probe {
    pub fn finish(&mut self) {
        self.widths.preferred = self.widths.preferred.max(self.line + self.floats);
        (self.line, self.floats) = (0., 0.);
        self.started = false;
    }

    /// Floats line up next to each other and to the text around them. Only
    /// the widest one counts where every line may break.
    pub fn float(&mut self, widths: Widths) {
        self.widths.minimum = self.widths.minimum.max(widths.minimum);
        self.floats += widths.preferred;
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
    /// The content width of a block that asks to follow its content. A table
    /// measures its cells on its own, so nothing is known inside those.
    pub fn hug(&self, id: NodeId, hug: Hug, style: &Computed, block: &Block) -> Option<f64> {
        let widths = self.boxes.get(&id)?;
        let edge = InlineBox {
            style,
            link: None,
            anchor: None,
            basis: block.width,
        };
        let width = match hug {
            Hug::Fit => widths.fit(block.width - edge.left() - edge.right()),
            Hug::Narrowest => widths.minimum,
            Hug::Widest => widths.preferred,
        };
        Some(style.width_range(Some(block.width)).fit(width))
    }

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
                    .picture(id, input.picture)
                    .filter(|p| p.width > 0 && p.height > 0)
                    .map(|p| Graphic::decoded(p, bare));
            }
        };
        // Sizes come from attributes, so only the final pass has to ask for
        // the drawing itself. A caller without one leaves its place empty.
        let drawn = (name == "svg" && !sizing)
            .then(|| self.picture(id, input.picture))
            .flatten();
        Some(Graphic {
            shown: drawn.map_or(picture::Shown::Blank(id), picture::Shown::Picture),
            natural,
            bare,
        })
    }

    fn picture(
        &mut self,
        id: NodeId,
        lookup: &dyn Fn(NodeId) -> Option<Picture>,
    ) -> Option<Picture> {
        // The resource callback can reflect image arrival. Resolve once per
        // layout so all passes see the same intrinsic size and image index.
        *self.pictures.entry(id).or_insert_with(|| lookup(id))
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
