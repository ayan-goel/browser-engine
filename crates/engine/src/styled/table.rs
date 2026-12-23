//! Sparse non-spanning tables. The source walk fixes link and anchor
//! ownership before visual ordering can move a header or footer.
use super::*;
use std::collections::HashSet;

mod captions;
pub(super) use captions::Captions;
mod columns;
mod place;
mod repair;
mod size;
pub(super) use place::Cursor;
pub(super) use size::{Blocks, Probe, image_width};

#[derive(Clone, Copy)]
struct Entry<'a> {
    id: NodeId,
    inherited: &'a Computed,
    link: Option<usize>,
}

impl<'a> Entry<'a> {
    fn role(self, input: &Input<'a>) -> Option<Display> {
        let style = input.styles.get(&self.id)?;
        // Images and breaks keep their existing replacement behavior.
        if matches!(&input.doc.get(self.id)?.kind, NodeKind::Element { name, .. } if matches!(name.as_str(), "img" | "br"))
        {
            return None;
        }
        Some(style.display)
    }

    fn owner(self, input: &Input<'a>) -> Owner<'a> {
        let plan = input.plan.as_ref().expect("tables bind source owners");
        let anchor = match &input.doc.get(self.id).unwrap().kind {
            NodeKind::Element { attributes, .. } => attributes
                .get("id")
                .filter(|key| plan.anchors.get(key.as_str()) == Some(&self.id)),
            _ => None,
        };
        Owner {
            style: &input.styles[&self.id],
            link: self.link,
            anchor,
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
    columns: Vec<size::Track>,
}

#[derive(Default)]
pub(super) struct Tables<'a> {
    grids: HashMap<NodeId, Grid<'a>>,
    skip: HashSet<NodeId>,
}

impl<'a> Tables<'a> {
    pub fn prepare(input: &Input<'a>, sizes: &mut atomic::Sizes) -> Self {
        let mut tables = Self::default();
        if input.plan.is_some() && input.styles.values().any(|s| s.display.is_table()) {
            // Parents precede children in repair order. Both probes see
            // completed nested widths, so depth never multiplies reflows.
            let grids = repair::collect(input, &mut tables.skip);
            for (id, mut grid) in grids.into_iter().rev() {
                grid.measure(input, &tables, sizes);
                tables.grids.insert(id, grid);
            }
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
