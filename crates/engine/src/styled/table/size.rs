use super::*;

#[derive(Clone, Copy)]
pub(in crate::styled) enum Probe {
    Min,
    Max,
}

#[derive(Default, Clone, Copy)]
pub(super) struct Track {
    pub(super) min: f64,
    pub(super) max: f64,
}

impl<'a> Owner<'a> {
    pub(super) fn inset(self, basis: f64) -> crate::css::Edges<f64> {
        InlineBox {
            style: self.style,
            link: self.link,
            anchor: None,
            basis,
        }
        .inset()
    }

    fn horizontal(self, basis: f64) -> f64 {
        let m = self.style.margin();
        let p = self.inset(basis);
        boxes::px(m.left, basis).unwrap_or_default()
            + boxes::px(m.right, basis).unwrap_or_default()
            + p.left
            + p.right
    }
}

impl<'a> Grid<'a> {
    pub(super) fn measure(
        &mut self,
        input: &Input<'a>,
        tables: &Tables<'a>,
        sizes: &mut atomic::Sizes,
    ) {
        let mut wide = Vec::new();
        for cell in self
            .groups
            .iter()
            .flat_map(|g| &g.rows)
            .flat_map(|r| &r.cells)
        {
            let bounds = cell.measure(input, tables, sizes);
            if cell.span.columns > 1 {
                wide.push((cell.span, bounds));
                continue;
            }
            let column = &mut self.columns[cell.span.column];
            column.min = column.min.max(bounds.min);
            column.max = column.max.max(bounds.max);
        }
        let gap = self.gap[0];
        self.declared.constrain(&mut self.columns);
        span::widen(&mut self.columns, wide, gap);
        self.declared.constrain_groups(&mut self.columns, gap);
        for caption in &self.captions {
            let min = caption.measure(input, tables, sizes).min;
            self.caption_min = self.caption_min.max(min);
        }
    }

    // Captions span the table's border box. They can widen the wrapper
    // without changing the grid's relative distribution of free space.
    fn floor(&self, basis: f64) -> f64 {
        let p = self.frame().inset(basis);
        self.caption_min - p.left - p.right
    }

    fn limits(&self) -> Track {
        // Spacing surrounds every column. A grid without one has no edges.
        let gaps = match self.columns.len() {
            0 => 0.,
            count => self.gap[0] * (count + 1) as f64,
        };
        Track {
            min: self.columns.iter().map(|c| c.min).sum::<f64>() + gaps,
            max: self.columns.iter().map(|c| c.max).sum::<f64>() + gaps,
        }
    }

    pub fn horizontal(&self, basis: f64) -> f64 {
        self.frame().horizontal(basis)
    }

    pub fn widths(&self, available: f64) -> (f64, Vec<f64>) {
        let Track { min, max } = self.limits();
        let target = self
            .frame()
            .style
            .content_width(Some(available))
            .unwrap_or_else(|| (available - self.frame().horizontal(available)).min(max));
        // The measured columns stay a floor under any maximum. Limits use
        // the frame because collapsed tables keep half of their outer lines.
        let limits = self.frame().style.width_range(Some(available));
        let target = limits.fit(target).max(min).max(self.floor(available));
        // CSS 2.2 leaves surplus distribution to the UA. Interpolate
        // between measured bounds, then share explicit excess equally.
        let fraction = if max > min {
            ((target - min) / (max - min)).min(1.)
        } else {
            0.
        };
        let excess = (target - max).max(0.) / self.columns.len().max(1) as f64;
        let widths = self
            .columns
            .iter()
            .map(|c| c.min + (c.max - c.min) * fraction + excess)
            .collect();
        (target, widths)
    }
}

impl Grid<'_> {
    pub fn nested_width(&self, probe: Probe) -> f64 {
        let grid = self;
        let limits = grid.limits();
        let declared = grid.frame().style.content_width(Some(0.));
        let natural = match probe {
            Probe::Min => limits.min,
            Probe::Max => limits.max,
        };
        grid.frame()
            .style
            .width_range(None)
            .fit(declared.unwrap_or(natural))
            .max(limits.min)
            .max(self.floor(0.))
            + grid.frame().horizontal(0.)
    }
}

impl<'a> Cell<'a> {
    fn measure(&self, input: &Input<'a>, tables: &Tables<'a>, sizes: &mut atomic::Sizes) -> Track {
        // A cyclic percentage has no definite basis during intrinsic
        // measurement. Resolve real dimensions again at the used width.
        let mut minimum = 0.;
        let mut edges = 0.;
        let mut limits = crate::css::Bounds::default();
        let caption = self.parent.display == Display::TableCaption && self.owner.is_some();
        if let Some(owner) = self.owner {
            let style = owner.style;
            let declared = (style.width().pixels(Some(0.)), None);
            limits = style.width_range_within(self.border, None);
            minimum = limits.fit(
                style
                    .content_size_within(self.border, Some(0.), declared)
                    .0
                    .unwrap_or_default(),
            );
            let p = self.inset(owner, 0.);
            edges = if caption {
                owner.horizontal(0.)
            } else {
                p.left + p.right
            };
        }
        // Measure atomic descendants once. Subsequent probes consume
        // their cached bounds without re-entering those subtrees.
        let mut measure = |probe: Option<Probe>| {
            let mut pending = Vec::new();
            self.schedule(&mut pending);
            let mut flow = Flow::new(Block::viewport(0.), input.measure);
            if probe.is_none() {
                flow.atomic.probe = Some(Default::default());
            }
            let (_, width, _) = walk(input, flow, tables, sizes, self.parent, pending, probe);
            // A cell never clips its longest word. Its maximum only
            // lowers the preferred width, unlike a caption's block box.
            let width = match probe {
                Some(Probe::Min) if !caption => width,
                _ => limits.fit(width),
            };
            width.max(minimum) + edges
        };
        if input.has_atoms {
            measure(None);
        }
        let min = measure(Some(Probe::Min));
        let max = if caption {
            min
        } else {
            measure(Some(Probe::Max)).max(min)
        };
        Track { min, max }
    }
}

// Probes retain only the outer width of a definite block. For auto
// widths include both edges around the widest descendant, without
// adding the trailing edge to unrelated siblings.
#[derive(Default)]
pub(in crate::styled) struct Blocks(Vec<(f64, f64)>);

impl Blocks {
    pub fn open(&mut self, flow: &Flow<'_>, style: &Computed, lines: &mut Lines<'_>, phase: Phase) {
        let edge = InlineBox {
            style,
            link: None,
            anchor: None,
            basis: flow.block.width,
        };
        let (width, _) = flow.block.dimensions(style, phase);
        let x = flow.block.x + edge.left();
        self.0.push((lines.widest, edge.right()));
        lines.widest = x + width.unwrap_or_default();
    }

    pub fn close(&mut self, block: &Block, lines: &mut Lines<'_>, style: &Computed) {
        let (previous, right) = self.0.pop().expect("every measured block was opened");
        let width = match style.width() {
            Length::Px(_) => block.x + block.width,
            _ => lines.widest,
        };
        let limits = style.width_range(None);
        let width = width.min(block.x + limits.max).max(block.x + limits.min);
        lines.widest = previous.max(width + right);
    }
}

pub(in crate::styled) fn image_width(
    flow: &Flow<'_>,
    style: &Computed,
    attributes: &std::collections::BTreeMap<String, String>,
    image: Option<Graphic>,
    probe: Probe,
) -> f64 {
    let edge = InlineBox {
        style,
        link: None,
        anchor: None,
        basis: flow.block.width,
    };
    let phase = Phase::new(flow, Some(probe));
    let width = picture::width(style, attributes, image, &flow.block, phase, flow.measure);
    flow.block.x + width + edge.left() + edge.right()
}
