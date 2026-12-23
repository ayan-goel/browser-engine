use super::*;

#[derive(Clone, Copy)]
pub(in crate::styled) enum Probe {
    Min,
    Max,
}

#[derive(Default, Clone, Copy)]
pub(super) struct Track {
    min: f64,
    max: f64,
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
        for row in self.groups.iter().flat_map(|group| &group.rows) {
            if row.cells.len() > self.columns.len() {
                self.columns.resize(row.cells.len(), Track::default());
            }
            for (cell, column) in row.cells.iter().zip(&mut self.columns) {
                // A cyclic percentage has no definite basis during intrinsic
                // measurement. Resolve cell padding again at the final width.
                let mut minimum = 0.;
                let mut edges = 0.;
                if let Some(owner) = cell.owner {
                    minimum = boxes::px(owner.style.width(), 0.).unwrap_or_default();
                    let p = owner.inset(0.);
                    edges = p.left + p.right;
                }
                // Measure atomic descendants once. Both grid passes then
                // consume their intrinsic widths without reflowing them.
                if input.has_atoms {
                    let mut pending = Vec::new();
                    cell.schedule(&mut pending);
                    let mut flow = Flow::new(Block::viewport(0.), input.measure);
                    flow.atomic.probe = Some(Default::default());
                    walk(input, flow, tables, sizes, cell.parent, pending, None);
                }
                let mut measure = |probe| {
                    let mut pending = Vec::new();
                    cell.schedule(&mut pending);
                    let flow = Flow::new(Block::viewport(0.), input.measure);
                    let (_, width) = walk(
                        input,
                        flow,
                        tables,
                        sizes,
                        cell.parent,
                        pending,
                        Some(probe),
                    );
                    width.max(minimum) + edges
                };
                column.min = column.min.max(measure(Probe::Min));
                column.max = column.max.max(measure(Probe::Max)).max(column.min);
            }
        }
    }

    fn limits(&self) -> Track {
        Track {
            min: self.columns.iter().map(|c| c.min).sum(),
            max: self.columns.iter().map(|c| c.max).sum(),
        }
    }

    pub(super) fn widths(&self, available: f64) -> (f64, Vec<f64>) {
        let Track { min, max } = self.limits();
        let target = boxes::px(self.owner.style.width(), available)
            .unwrap_or_else(|| (available - self.owner.horizontal(available)).min(max))
            .max(min);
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
        let declared = boxes::px(grid.owner.style.width(), 0.);
        let natural = match probe {
            Probe::Min => limits.min,
            Probe::Max => limits.max,
        };
        declared.unwrap_or(natural).max(limits.min) + grid.owner.horizontal(0.)
    }
}

// Probes retain only the outer width of a definite block. For auto
// widths include both edges around the widest descendant, without
// adding the trailing edge to unrelated siblings.
#[derive(Default)]
pub(in crate::styled) struct Blocks(Vec<(f64, f64)>);

impl Blocks {
    pub fn open(&mut self, flow: &Flow<'_>, style: &Computed, lines: &mut Lines<'_>) {
        let edge = InlineBox {
            style,
            link: None,
            anchor: None,
            basis: flow.block.width,
        };
        let (width, _) = flow.block.dimensions(style);
        let x = flow.block.x + edge.left();
        self.0.push((lines.widest, edge.right()));
        lines.widest = x + width.unwrap_or_default();
    }

    pub fn close(&mut self, block: &Block, lines: &mut Lines<'_>, style: &Computed) {
        let (previous, right) = self.0.pop().expect("every measured block was opened");
        let width = match style.width() {
            Length::Px(w) => block.x + w,
            _ => lines.widest,
        };
        lines.widest = previous.max(width + right);
    }
}

pub(in crate::styled) fn image_width(
    flow: &Flow<'_>,
    style: &Computed,
    attributes: &std::collections::BTreeMap<String, String>,
    image: Option<Picture>,
) -> f64 {
    let edge = InlineBox {
        style,
        link: None,
        anchor: None,
        basis: flow.block.width,
    };
    let width = image
        .map(|p| p.size(style, attributes, &flow.block).0)
        .or_else(|| picture::declared(style, attributes, &flow.block).0)
        .unwrap_or_else(|| {
            attributes
                .get("alt")
                .map_or(0., |s| (flow.measure)(s, style.font))
        });
    flow.block.x + width + edge.left() + edge.right()
}
