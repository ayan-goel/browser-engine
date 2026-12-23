//! Default horizontal flex layout. One cursor owns the row while the
//! existing iterative formatter measures or places each item's contents.
use super::*;
use crate::css::Bounds;
use atomic::Widths;
use std::ops::Range;
use visit::Entry;

mod items;
mod place;
mod size;

struct ItemBox<'a> {
    range: Range<usize>,
    edge: Option<InlineBox<'a>>,
    image: Option<Picture>,
    widths: Widths,
    x: f64,
    width: f64,
    height: Option<f64>,
    // Used content limits against the container at placement.
    wide: Bounds,
    tall: Bounds,
    // Controls and images can compress below their natural width.
    replaced: bool,
    first: usize,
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
    let mut items = items::collect(&children, input, flow, sizes);
    if flow.atomic.probe.is_none() {
        size::distribute(&mut items, &flow.block);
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
        intrinsic: Widths::default(),
        baseline: None,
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
                let widths = item.basis(content, &parent, true);
                self.intrinsic.preferred += widths.preferred + item.extra();
                self.intrinsic.minimum += widths.minimum + item.extra();
            } else {
                flow.block.gap();
                self.natural = self.natural.max(item.outer_height(&flow.block, parent.y));
                if self.next == 1 {
                    self.baseline = flow.atomic.first_baseline;
                }
                flow.scene.height = flow.scene.height.max(flow.block.y);
            }
            flow.block = parent;
        }
        let Some(item) = self.items.get_mut(self.next) else {
            if let Some(probe) = flow.atomic.probe.as_mut() {
                sizes.boxes.insert(self.parent.id, self.intrinsic);
                probe.widths.include(self.intrinsic);
            } else {
                self.finish(flow);
            }
            return self.parent.inherited;
        };
        let children = &self.children[item.range.clone()];
        let entry = children[0];
        let style = item.edge.map_or(self.parent.inherited, |e| e.style);
        let block = item.open(flow, style);
        self.outer = Some(std::mem::replace(&mut flow.block, block));
        self.next += 1;
        let input = self.input;
        let edge = item.edge;
        let image = item.image;
        let heights = item.tall;
        if let Some(edge) = edge
            && let Some(face) = form::Face::read(input.doc, input.doc.get(entry.id).unwrap())
        {
            // The cursor owns the border box. Fit only the contents here
            // so flex allocation never subtracts the same edges twice.
            let (width, height) = face.intrinsic(style, flow.measure);
            if let Some(probe) = flow.atomic.probe.as_mut() {
                probe.widths = Widths {
                    minimum: width,
                    preferred: width,
                };
            } else {
                let height = *item.height.get_or_insert(heights.fit(height));
                flow.block.height = Some(height);
                let bounds = Rect {
                    x: flow.block.x,
                    y: flow.block.y,
                    width: item.width,
                    height,
                };
                face.paint(flow, bounds, edge);
            }
            pending.push(Visit::Flex(self));
            return style;
        }
        if let Some(edge) = edge {
            pending.push(Visit::Flex(self));
            let node = input.doc.get(entry.id).unwrap();
            let NodeKind::Element { name, attributes } = &node.kind else {
                unreachable!()
            };
            let plan = input.plan.as_ref().unwrap();
            if let Some(&n) = plan.numbers.get(&entry.id) {
                lines.marker =
                    marker::emit(flow, flow.block.x - edge.inset().left, style, entry.link, n);
            }
            if name == "img" {
                if let Some(probe) = flow.atomic.probe.as_mut() {
                    // A percentage basis is unresolved in this pass. Keep
                    // the intrinsic image floor until placement can cap it.
                    let phase = Phase::Intrinsic;
                    let width = flow.block.dimensions(style, phase).0;
                    if let Some(pic) = image {
                        let natural = f64::from(pic.width);
                        let preferred = if matches!(style.width(), Length::Percent(_)) {
                            natural
                        } else {
                            pic.size(style, &flow.block, phase).0
                        };
                        probe.widths = Widths {
                            minimum: natural.min(preferred),
                            preferred,
                        };
                    } else if let Some(width) = width {
                        probe.widths = Widths {
                            minimum: width,
                            preferred: width,
                        };
                        return style;
                    }
                }
                if image.is_none()
                    && let Some(alt) = attributes.get("alt")
                {
                    lines.text(
                        alt,
                        Inline::new(style, entry.link),
                        style.white_space(),
                        flow,
                    );
                }
            } else if style.display.is_flex() {
                pending.push(row(
                    Entry {
                        inherited: style,
                        ..entry
                    },
                    input,
                    flow,
                    sizes,
                    heights,
                ));
            } else {
                if style.display.is_grid() {
                    grid::Rows::begin(grids, entry.id, pending, flow, sizes, heights);
                }
                Visit::children(pending, &node.children, style, entry.link);
                plan.prepend(entry.id, style, pending);
            }
        } else {
            let end = pending.len();
            pending.extend(
                children
                    .iter()
                    .rev()
                    .map(|e| Visit::Enter(e.id, e.inherited, e.link, 0)),
            );
            pending.insert(end, Visit::Flex(self));
        }
        style
    }
}
