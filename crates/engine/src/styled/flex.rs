//! Default horizontal flex layout. One cursor owns the row while the
//! existing iterative formatter measures or places each item's contents.
use super::*;
use crate::css::{Align, Bounds};
use atomic::Widths;
use std::ops::Range;
use visit::Entry;

mod align;
mod items;
mod justify;
mod line;
mod place;
mod schedule;
mod size;

struct ItemBox<'a> {
    range: Range<usize>,
    edge: Option<InlineBox<'a>>,
    image: Option<Picture>,
    main: line::Flexible,
    x: f64,
    width: f64,
    height: Option<f64>,
    // Used content limits against the container at placement.
    wide: Bounds,
    tall: Bounds,
    // Controls and images can compress below their natural width.
    replaced: bool,
    first: usize,
    align: Align,
}

pub(super) struct Cursor<'a> {
    input: &'a Input<'a>,
    parent: Entry<'a>,
    children: Vec<Entry<'a>>,
    items: Vec<ItemBox<'a>>,
    next: usize,
    outer: Option<Block>,
    heights: Bounds,
    natural: f64,
    intrinsic: Widths,
    baseline: Option<f64>,
    previous: Option<f64>,
    // Present only if some item can move across the line.
    aside: Option<align::Aside>,
}

pub(super) fn row<'a>(
    parent: Entry<'a>,
    input: &'a Input<'a>,
    flow: &mut Flow<'a>,
    sizes: &mut atomic::Sizes,
    heights: Bounds,
) -> Visit<'a> {
    let mut children = parent.children(input);
    // A positioned child contributes neither a flex basis nor a text
    // boundary. Default alignment puts its static origin at content start.
    children.retain(|entry| {
        if input
            .styles
            .get(&entry.id)
            .is_some_and(Computed::positioned)
        {
            if flow.atomic.probe.is_none() {
                position::capture(&mut flow.scene, &flow.block, entry.id, entry.link);
            }
            false
        } else {
            true
        }
    });
    let style = parent.inherited.flex();
    let mut items = items::collect(&children, style.items, input, flow, sizes);
    let mut intrinsic = Widths::default();
    let mut aside = None;
    if flow.atomic.probe.is_none() {
        let gap = style.column_gap(Some(flow.block.width));
        size::distribute(&mut items, &flow.block, gap, style.justify);
        aside = align::Aside::needed(&items);
    } else {
        // Percentage gaps have no basis yet. Fixed ones separate items
        // under both contributions, since this line never wraps.
        let gaps = style.column_gap(None) * items.len().saturating_sub(1) as f64;
        intrinsic.minimum = gaps;
        intrinsic.preferred = gaps;
    }
    Visit::Flex(Box::new(Cursor {
        input,
        parent,
        children,
        items,
        next: 0,
        outer: None,
        heights,
        natural: 0.,
        intrinsic,
        baseline: None,
        previous: flow.atomic.first_baseline,
        aside,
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
        // A row resumes once after each complete item. A nested row
        // leaves its aggregate in the same probe as ordinary block content.
        if let Some(parent) = self.outer.take() {
            lines.finish(flow, None);
            lines.marker = None;
            flow.contain_floats();
            let item = &self.items[self.next - 1];
            if let Some(probe) = flow.atomic.probe.as_mut() {
                let content = std::mem::take(probe).widths;
                sizes
                    .boxes
                    .insert(self.children[item.range.start].id, content);
                let widths = item.contribution(content);
                self.intrinsic.preferred += widths.preferred + item.extra();
                self.intrinsic.minimum += widths.minimum + item.extra();
            } else {
                flow.block.gap();
                flow.scene.height = flow.scene.height.max(flow.block.y);
                if let Some(aside) = &mut self.aside {
                    aside.collect(item, flow);
                } else {
                    self.natural = self.natural.max(item.outer_height(&flow.block, parent.y));
                    if self.next == 1 {
                        self.baseline = flow.atomic.first_baseline;
                    }
                }
            }
            flow.block = parent;
        }
        let Some(item) = self.items.get_mut(self.next) else {
            if let Some(probe) = flow.atomic.probe.as_mut() {
                sizes.boxes.insert(self.parent.id, self.intrinsic);
                probe.widths.include(self.intrinsic);
            } else if let Some(aside) = self.aside.take() {
                self.align(aside, flow);
            } else {
                self.finish(flow);
            }
            return self.parent.inherited;
        };
        let style = item.edge.map_or(self.parent.inherited, |e| e.style);
        let block = if let Some(aside) = &mut self.aside {
            aside.begin(flow);
            item.open(flow, style, 0.)
        } else {
            let top = flow.block.y;
            item.open(flow, style, top)
        };
        self.outer = Some(std::mem::replace(&mut flow.block, block));
        self.next += 1;
        self.schedule(flow, lines, pending, sizes, grids)
    }
}
