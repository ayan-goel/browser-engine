//! Grids with explicit tracks, placement or alignment. One cursor sizes
//! columns, formats each item once at its final width, then sizes rows.
//! Plain grids keep the streamed rows of the grid module.
use super::*;
use crate::css::{Align, Bounds, Content, Flow as Fill, Grid};
use atomic::Widths;
use flex::ItemBox;
use visit::Entry;

mod areas;
mod axis;
mod demand;
mod items;
mod occupied;
mod rows;
mod size;
mod spread;
mod steps;
#[cfg(test)]
mod tests;
mod track;
use areas::{Area, Placement};
use axis::{Edges, Room, Template};
use demand::Space;
use track::Track;

pub(super) struct Cursor<'a> {
    input: &'a Input<'a>,
    parent: Entry<'a>,
    children: Vec<Entry<'a>>,
    items: Vec<ItemBox<'a>>,
    areas: Vec<Area>,
    // Columns while measuring, rows while placing.
    tracks: Vec<Track>,
    room: Room,
    // Items in formatting order, with those that need final rows last.
    order: Vec<usize>,
    waiting: usize,
    next: usize,
    // The item whose contents are open.
    open: usize,
    outer: Option<Block>,
    aside: flex::Aside,
    // Used row edges and container height, once every row is final.
    rows: Option<(Edges, f64)>,
    previous: Option<f64>,
}

/// Return the children in flow when implicit rows cannot express the grid.
pub(super) fn explicit<'a>(parent: Entry<'a>, input: &'a Input<'a>) -> bool {
    let style = parent.inherited;
    let flex = style.flex();
    let aligned = |v| !matches!(v, Align::Auto | Align::Normal | Align::Stretch);
    style.grid().is_some()
        || flex.justify != Content::Normal
        || flex.lines != Content::Normal
        || aligned(flex.items)
        || parent.children(input).iter().any(|child| {
            // Text reports its parent, whose own placement is not an item's.
            input.styles.get(&child.id).is_some_and(|style| {
                !style.positioned()
                    && (style.flex().order != 0
                        || aligned(style.flex().own)
                        || style.grid().is_some_and(Grid::is_item))
            })
        })
}

pub(super) fn open<'a>(
    parent: Entry<'a>,
    input: &'a Input<'a>,
    flow: &mut Flow<'a>,
    sizes: &mut atomic::Sizes,
    heights: Bounds,
) -> Visit<'a> {
    let measuring = flow.atomic.probe.is_some();
    let children = flex::in_flow(parent, input, flow);
    let style = parent.inherited;
    let mut items = flex::collect(&children, style.flex(), input, flow, sizes);
    let width = (!measuring).then_some(flow.block.width);
    let wide = Room {
        size: width,
        limits: Bounds::default(),
        gap: style.flex().column_gap(width),
    };
    let tall = Room {
        size: flow.block.height.filter(|_| !measuring),
        limits: heights,
        gap: style.flex().row_gap(flow.block.height),
    };
    let budget = &mut sizes.slots[usize::from(measuring)];
    let grid = style.grid();
    let list = |axis: usize| grid.and_then(|g| g.template[axis].as_ref());
    let columns = Template::new(list(0), &wide, budget);
    let rows = Template::new(list(1), &tall, budget);
    let lines = items.iter().map(|item| {
        // Anonymous text has no style and no placement of its own.
        let style = input.styles.get(&children[item.range.start].id);
        style
            .and_then(Computed::grid)
            .map_or_else(Default::default, |g| g.lines)
    });
    let flow_axis = grid.map_or(Fill::Row, |g| g.flow);
    let explicit = [columns.count, rows.count];
    let Placement {
        areas,
        counts,
        before,
    } = areas::place(lines, explicit, flow_axis, budget);
    let axis = |template: Template<'_>, axis: usize, room: &Room| {
        let auto = grid.and_then(|g| g.auto[axis].as_ref());
        let used = areas.iter().map(|area| area[axis].clone());
        template.tracks(auto, before[axis], counts[axis], room.size, used)
    };
    let mut columns = axis(columns, 0, &wide);
    let mut order: Vec<_> = (0..items.len()).collect();
    let mut waiting = 0;
    let (tracks, room) = if measuring {
        (columns, wide)
    } else {
        let content = style.flex().justify;
        let demands = items::widths(&items, &children, &areas, sizes);
        axis::sizer(&mut columns, wide.gap, content).run(&demands, wide.space());
        let edges = Edges::new(&columns, flow.block.width, wide.gap, content);
        let own = grid.map_or(Align::Normal, |g| g.items);
        let rows = axis(rows, 1, &tall);
        for (item, area) in items.iter_mut().zip(&areas) {
            let id = children[item.range.start].id;
            let slot = edges.area(&area[0]);
            let slot = flow.block.x + slot.start..flow.block.x + slot.end;
            items::fit(item, slot, own, input.styles.get(&id), sizes.boxes[&id]);
        }
        // Rows that ignore their contents are final after the others. Their
        // items format last and can then resolve heights against them.
        let ready = |&i: &usize| {
            let area = &rows[areas[i][1].clone()];
            !items[i].on_baseline() && axis::independent(area, tall.size.is_some())
        };
        waiting = order.iter().filter(|i| ready(i)).count();
        if waiting > 0 {
            order.sort_by_key(ready);
        }
        (rows, tall)
    };
    Visit::Tracks(Box::new(Cursor {
        input,
        parent,
        children,
        waiting: items.len() - waiting,
        items,
        areas,
        tracks,
        room,
        order,
        next: 0,
        open: 0,
        outer: None,
        aside: flex::Aside::default(),
        rows: None,
        previous: flow.atomic.first_baseline,
    }))
}

impl<'a> Cursor<'a> {
    pub fn advance(
        mut self: Box<Self>,
        flow: &mut Flow<'a>,
        lines: &mut Lines<'a>,
        pending: &mut Vec<Visit<'a>>,
        sizes: &mut atomic::Sizes,
        grids: &mut Vec<grid::Rows<'a>>,
    ) -> &'a Computed {
        let measuring = flow.atomic.probe.is_some();
        if let Some(parent) = self.outer.take() {
            lines.finish(flow, None);
            lines.marker = None;
            flow.contain_floats();
            let item = &self.items[self.open];
            if let Some(probe) = flow.atomic.probe.as_mut() {
                let content = std::mem::take(probe).widths;
                let id = self.children[item.range.start].id;
                sizes.boxes.insert(id, content);
            } else {
                flow.block.gap();
                flow.scene.height = flow.scene.height.max(flow.block.y);
                self.aside.collect(item, flow, &mut sizes.again);
            }
            flow.block = parent;
        }
        if !measuring && self.next == self.waiting && self.rows.is_none() {
            self.settle(flow);
        }
        let again = if self.next == self.items.len() && !measuring {
            self.again(&mut sizes.again)
        } else {
            None
        };
        let repeat = again.as_ref().map(|again| again.item);
        let Some(index) = repeat.or_else(|| self.order.get(self.next).copied()) else {
            if let Some(probe) = flow.atomic.probe.as_mut() {
                let widths = self.contribution(sizes);
                sizes.boxes.insert(self.parent.id, widths);
                probe.widths.include(widths);
            } else {
                self.place(flow);
            }
            return self.parent.inherited;
        };
        let item = &mut self.items[index];
        let style = item.edge.map_or(self.parent.inherited, |e| e.style);
        let area = self.rows.as_ref().map(|(edges, _)| {
            let row = edges.area(&self.areas[index][1]);
            row.end - row.start
        });
        if !measuring {
            if let Some(again) = &again {
                item.height = Some(again.height);
            } else {
                items::raise(item, area);
            }
            self.aside.begin(flow);
        }
        let block = item.open(flow, style, 0., area);
        self.outer = Some(std::mem::replace(&mut flow.block, block));
        let resume = pending.len();
        pending.push(Visit::Finish);
        let context = flex::Context {
            input: self.input,
            parent: self.parent.inherited,
            children: &self.children,
        };
        let style = flex::contents(item, context, flow, lines, pending, sizes, grids);
        self.next += usize::from(again.is_none());
        self.open = index;
        pending[resume] = Visit::Tracks(self);
        style
    }

    // Both widths of the container come from its own sizing steps.
    fn contribution(&mut self, sizes: &atomic::Sizes) -> Widths {
        let demands = items::widths(&self.items, &self.children, &self.areas, sizes);
        let content = self.parent.inherited.flex().justify;
        let mut sizer = axis::sizer(&mut self.tracks, self.room.gap, content);
        Widths {
            minimum: sizer.run(&demands, Space::Minimum),
            preferred: sizer.run(&demands, Space::Content(Bounds::default())),
        }
    }
}
