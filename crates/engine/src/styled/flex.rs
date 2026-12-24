//! Flex layout. One cursor owns every line of a container while the
//! existing iterative formatter measures or places each item's contents.
use super::*;
use crate::css::{Align, Basis, Bounds, Direction, Wrap};
use atomic::Widths;
use std::ops::Range;
use visit::Entry;

mod align;
mod column;
mod items;
mod justify;
mod line;
mod lines;
mod place;
mod schedule;
mod size;
mod wrap;
pub(super) use align::{Aside, Layer, shift};
pub(super) use items::collect;
pub(super) use justify::Spacing;
pub(super) use schedule::{Context, contents};

pub(super) struct ItemBox<'a> {
    pub range: Range<usize>,
    pub edge: Option<InlineBox<'a>>,
    pub image: Option<Picture>,
    main: line::Flexible,
    pub column: bool,
    // Outer start edge along the main axis.
    start: f64,
    pub x: f64,
    pub width: f64,
    pub height: Option<f64>,
    // Used content limits against the container at placement.
    pub wide: Bounds,
    pub tall: Bounds,
    // Controls and images can compress below their natural width.
    pub replaced: bool,
    first: usize,
    pub align: Align,
}

pub(super) struct Cursor<'a> {
    input: &'a Input<'a>,
    parent: Entry<'a>,
    children: Vec<Entry<'a>>,
    items: Vec<ItemBox<'a>>,
    // Line ends. Empty for a container that never wraps.
    breaks: Vec<usize>,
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

/// The children that take part in layout, across boxless wrappers.
pub(super) fn in_flow<'a>(
    parent: Entry<'a>,
    input: &'a Input<'a>,
    flow: &mut Flow<'a>,
) -> Vec<Entry<'a>> {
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
    children
}

pub(super) fn row<'a>(
    parent: Entry<'a>,
    input: &'a Input<'a>,
    flow: &mut Flow<'a>,
    sizes: &mut atomic::Sizes,
    heights: Bounds,
) -> Visit<'a> {
    let children = in_flow(parent, input, flow);
    let style = parent.inherited.flex();
    let mut items = items::collect(&children, style, input, flow, sizes);
    let mut intrinsic = Widths::default();
    let mut aside = None;
    let mut breaks = Vec::new();
    if flow.atomic.probe.is_none() {
        if !style.direction.vertical() {
            let width = Some(flow.block.width);
            let line = justify::Line {
                start: flow.block.x,
                length: width,
                limits: Bounds::default(),
                gap: style.column_gap(width),
                content: style.justify,
                direction: style.direction,
            };
            if style.wrap == Wrap::None {
                line.distribute(&mut items);
            } else {
                breaks = wrap::breaks(&items, flow.block.width, line.gap);
                let mut start = 0;
                for &end in &breaks {
                    line.distribute(&mut items[start..end]);
                    start = end;
                }
            }
            for item in &mut items {
                item.width = item.main.used;
                item.x = item.start + item.edge.map_or(0., |edge| edge.left());
            }
        }
        aside = align::Aside::needed(&items, style);
    } else if !style.direction.vertical() {
        // Percentage gaps have no basis yet. Fixed ones separate items
        // unless every one can take a line of its own.
        let gaps = style.column_gap(None) * items.len().saturating_sub(1) as f64;
        if style.wrap == Wrap::None {
            intrinsic.minimum = gaps;
        }
        intrinsic.preferred = gaps;
    }
    Visit::Flex(Box::new(Cursor {
        input,
        parent,
        children,
        items,
        breaks,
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
                if item.column {
                    self.intrinsic.include(item.cross_contribution(content));
                } else {
                    let widths = item.contribution(content);
                    self.intrinsic.preferred += widths.preferred + item.extra();
                    let minimum = widths.minimum + item.extra();
                    if self.parent.inherited.flex().wrap == Wrap::None {
                        self.intrinsic.minimum += minimum;
                    } else {
                        self.intrinsic.minimum = self.intrinsic.minimum.max(minimum);
                    }
                }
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
                if self.parent.inherited.flex().direction.vertical() {
                    self.stack(aside, flow);
                } else {
                    self.align(aside, flow);
                }
            } else {
                self.finish(flow);
            }
            return self.parent.inherited;
        };
        let style = item.edge.map_or(self.parent.inherited, |e| e.style);
        // Only a single row already knows the height of its line.
        let single = !item.column && self.parent.inherited.flex().wrap == Wrap::None;
        let line = flow.block.height.filter(|_| single);
        let block = if let Some(aside) = &mut self.aside {
            aside.begin(flow);
            item.open(flow, style, 0., line)
        } else {
            let top = flow.block.y;
            item.open(flow, style, top, line)
        };
        self.outer = Some(std::mem::replace(&mut flow.block, block));
        // Resume below the contents, once they have all been laid out.
        let resume = pending.len();
        pending.push(Visit::Finish);
        let context = Context {
            input: self.input,
            parent: self.parent.inherited,
            children: &self.children,
        };
        let item = &mut self.items[self.next];
        let style = contents(item, context, flow, lines, pending, sizes, grids);
        self.next += 1;
        pending[resume] = Visit::Flex(self);
        style
    }
}
