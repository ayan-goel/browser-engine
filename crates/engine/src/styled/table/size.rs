use super::*;

#[derive(Clone, Copy)]
pub(in crate::styled) enum Probe {
    Min,
    Max,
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
            if cell.span.columns > 1 || cell.span.wide {
                wide.push((cell.span, bounds));
                continue;
            }
            self.columns[cell.span.column].meet(bounds);
        }
        let gap = self.gap[0];
        self.declared.constrain(&mut self.columns);
        span::widen(&mut self.columns, wide, gap);
        track::cap(&mut self.columns);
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

    fn limits(&self) -> (f64, f64) {
        // Spacing surrounds every column. A grid without one has no edges.
        let gaps = self.gaps();
        (
            self.columns.iter().map(|c| c.min).sum::<f64>() + gaps,
            self.columns.iter().map(|c| c.max).sum::<f64>() + gaps,
        )
    }

    fn gaps(&self) -> f64 {
        match self.columns.len() {
            0 => 0.,
            count => self.gap[0] * (count + 1) as f64,
        }
    }

    pub fn horizontal(&self, basis: f64) -> f64 {
        self.frame().horizontal(basis)
    }

    pub fn widths(&self, available: f64) -> (f64, Vec<f64>) {
        let (min, _) = self.limits();
        let gaps = self.gaps();
        let target = self
            .frame()
            .style
            .content_width(Some(available))
            .unwrap_or_else(|| {
                let room = available - self.frame().horizontal(available);
                room.min(track::wish(&self.columns) + gaps)
            });
        // The measured columns stay a floor under any maximum. Limits use
        // the frame because collapsed tables keep half of their outer lines.
        let limits = self.frame().style.width_range(Some(available));
        let target = limits.fit(target).max(min).max(self.floor(available));
        let widths = track::divide(&self.columns, target - gaps);
        (target, widths)
    }
}

impl Grid<'_> {
    pub fn nested_width(&self, probe: Probe) -> f64 {
        let grid = self;
        let limits = grid.limits();
        let declared = grid.frame().style.content_width(Some(0.));
        let natural = match probe {
            Probe::Min => limits.0,
            Probe::Max => limits.1,
        };
        grid.frame()
            .style
            .width_range(None)
            .fit(declared.unwrap_or(natural))
            .max(limits.0)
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
        let mut track = Track::default();
        let caption = self.parent.display == Display::TableCaption && self.owner.is_some();
        if let Some(owner) = self.owner {
            let style = owner.style;
            let width = style.width();
            let declared = (width.pixels(Some(0.)), None);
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
            if !caption {
                track.fixed = matches!(width, Length::Px(_));
                if let Length::Percent(percent) = width {
                    track.percent = percent.clamp(0., 100.);
                }
            }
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
            width
        };
        if input.has_atoms {
            measure(None);
        }
        // A cell never clips its longest word. Its own width is a wish that
        // a narrow table may refuse, unlike a caption's block box.
        let longest = measure(Some(Probe::Min));
        if caption {
            let min = limits.fit(longest).max(minimum) + edges;
            return Track {
                min,
                max: min,
                ..track
            };
        }
        track.min = longest.max(limits.min) + edges;
        track.max = if track.fixed {
            minimum + edges
        } else {
            limits.fit(measure(Some(Probe::Max))) + edges
        }
        .max(track.min);
        track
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
