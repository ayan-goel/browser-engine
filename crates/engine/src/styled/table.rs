//! Sparse tables. The source walk fixes link and anchor
//! ownership before visual ordering can move a header or footer.
use super::*;
use std::collections::HashSet;

mod captions;
pub(super) use captions::Captions;
mod beside;
mod cells;
mod collapse;
mod columns;
mod fixed;
mod joints;
mod lattice;
mod layers;
mod place;
mod probes;
mod repair;
mod settle;
mod size;
mod track;
use track::Track;
mod span;
mod tracks;
pub(super) use place::Cursor;
pub(super) use probes::{Blocks, image_width};
pub(super) use size::Probe;

use crate::css::Edges;
use cells::Placed;
pub(super) use span::Slots;
use span::Span;
use visit::Entry;

impl<'a> Entry<'a> {
    fn role(self, input: &Input<'a>) -> Option<Display> {
        let style = input.styles.get(&self.id)?;
        // Images and breaks keep their existing replacement behavior.
        if matches!(&input.doc.get(self.id)?.kind, NodeKind::Element { name, .. } if picture::replaced(name) || name == "br")
        {
            return None;
        }
        Some(style.display)
    }

    fn owner(self, input: &Input<'a>) -> Owner<'a> {
        Owner {
            style: &input.styles[&self.id],
            link: self.link,
            anchor: self.anchor(input),
        }
    }
}

#[derive(Clone, Copy)]
struct Owner<'a> {
    style: &'a Computed,
    link: Option<usize>,
    anchor: Option<&'a String>,
}

struct Cell<'a> {
    owner: Option<Owner<'a>>,
    parent: &'a Computed,
    span: Span,
    // Used border widths. A collapsed grid substitutes its halves.
    border: Edges<f64>,
    content: Vec<Entry<'a>>,
}

impl<'a> Cell<'a> {
    fn schedule(&self, pending: &mut Vec<Visit<'a>>) {
        pending.extend(
            self.content
                .iter()
                .rev()
                .map(|e| Visit::Enter(e.id, e.inherited, e.link, 0)),
        );
    }
}

struct Row<'a> {
    owner: Option<Owner<'a>>,
    cells: Vec<Cell<'a>>,
}

struct Group<'a> {
    owner: Option<Owner<'a>>,
    rows: Vec<Row<'a>>,
}

pub(super) struct Grid<'a> {
    owner: Owner<'a>,
    pub inline: bool,
    captions: Vec<Cell<'a>>,
    caption_min: f64,
    declared: columns::Columns<'a>,
    groups: Vec<Group<'a>>,
    columns: Vec<Track>,
    // Horizontal and vertical space around every cell.
    gap: [f64; 2],
    collapsed: Option<Box<collapse::Collapsed>>,
    // Row spans make earlier geometry depend on later rows, and spacing
    // or shared borders paint across cells at the end. Other grids
    // finish and paint each row as it closes, with no retained cells.
    settles: bool,
    /// The first row alone decides the widths, whatever the cells hold.
    fixed: bool,
}

impl<'a> Grid<'a> {
    pub fn style(&self) -> &'a Computed {
        self.owner.style
    }

    // Shared borders replace the table's own padding and border.
    fn frame(&self) -> Owner<'_> {
        match &self.collapsed {
            Some(shared) => Owner {
                style: &shared.frame,
                ..self.owner
            },
            None => self.owner,
        }
    }
}

impl Cell<'_> {
    fn inset(&self, owner: Owner<'_>, basis: f64) -> Edges<f64> {
        let edges = owner.inset(basis);
        let own = owner.style.border_width;
        if own == self.border {
            return edges;
        }
        Edges {
            top: edges.top - own.top + self.border.top,
            right: edges.right - own.right + self.border.right,
            bottom: edges.bottom - own.bottom + self.border.bottom,
            left: edges.left - own.left + self.border.left,
        }
    }
}

#[derive(Default)]
pub(super) struct Tables<'a> {
    grids: HashMap<NodeId, Grid<'a>>,
    skip: HashSet<NodeId>,
}

impl<'a> Tables<'a> {
    pub fn prepare(input: &Input<'a>, sizes: &mut atomic::Sizes) -> Self {
        let mut tables = Self::default();
        // Parents precede children in repair order. Both probes see
        // completed nested widths, so depth never multiplies reflows.
        let grids = repair::collect(input, &mut tables.skip);
        for (id, mut grid) in grids.into_iter().rev() {
            grid.measure(input, &tables, sizes);
            tables.grids.insert(id, grid);
        }
        tables
    }

    pub fn get(&self, id: NodeId) -> Option<&Grid<'a>> {
        self.grids.get(&id)
    }

    pub fn skips(&self, id: NodeId) -> bool {
        self.skip.contains(&id)
    }
}
