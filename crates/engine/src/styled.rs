//! Normal flow over a document-scoped map of computed fixture styles.
use crate::css::{Computed, Display, Length, WhiteSpace};
use crate::html::{Document, NodeId, NodeKind};
use crate::layout::{Font, Item, Paint, Rect, Run, Scene};
use std::collections::HashMap;

mod boxes;
mod fragments;
mod inline;
mod input;
mod lines;
mod links;
mod marker;
mod picture;
mod replacement;
mod ruby;
mod run_in;
mod table;
mod trim;
use input::{Flow, Input, Measure};
pub use input::{layout, with_images};
pub use picture::Picture;
#[cfg(test)]
mod tests;

use boxes::{Block, BoxStart};
use inline::{Inline, InlineBox};
use lines::Lines;
use replacement::Replacement;

mod visit;
use visit::Visit;

fn walk<'a>(
    input: &'a Input<'a>,
    mut flow: Flow<'a>,
    tables: &'a table::Tables<'a>,
    mut block_style: &'a Computed,
    mut pending: Vec<Visit<'a>>,
    probe: Option<table::Probe>,
) -> (Flow<'a>, f64) {
    let mut suspended = Vec::new();
    let mut lines = Lines::for_font(block_style.font);
    lines.max_content = matches!(probe, Some(table::Probe::Max));
    let plan = &input.plan;
    let ruby = ruby::Context::new(input.doc, input.styles, &input.trimmed, plan.as_ref());
    // Keep formatting contexts off the native call stack even at the
    // parser's maximum nesting depth. Reject foreign style handles by lookup.
    let mut counter = None;
    let mut widths = table::Blocks::default();
    while let Some(action) = pending.pop() {
        let (id, inherited, mut link, siblings_end) = match action {
            Visit::Enter(id, style, link, end) => {
                if tables.skips(id) {
                    continue;
                }
                if let Some(plan) = plan
                    && !plan.enter(id, &mut pending, &mut lines, &mut flow)
                {
                    continue;
                }
                (id, style, link, end)
            }
            Visit::Prefix(id, style, link) => (id, style, link, 0),
            Visit::Boundary(_) => unreachable!("source traversal only"),
            Visit::Table(cursor) => {
                lines.finish(&mut flow, None);
                block_style = cursor.advance(&mut flow, &mut pending);
                lines.block_font = block_style.font;
                continue;
            }
            Visit::Finish => {
                lines.finish(&mut flow, None);
                continue;
            }
            Visit::RestoreCounter(saved) => {
                counter = saved;
                continue;
            }
            Visit::RestoreWrap(before, wraps) => {
                lines.restore_wrap(before, wraps);
                continue;
            }
            Visit::End(edge) => {
                lines.end(edge, &mut flow);
                continue;
            }
            Visit::Close(start, mut parent, outer, link) => {
                let resume = suspended.pop().expect("every block suspends its parent");
                lines.finish_block(&mut flow, resume);
                if probe.is_some() {
                    widths.close(&flow.block, &mut lines, block_style);
                }
                start.close(flow.block, &mut parent, block_style, &mut flow.scene, link);
                block_style = outer;
                lines.block_font = outer.font;
                flow.block = parent;
                continue;
            }
        };
        let Some(node) = input.doc.get(id) else {
            continue;
        };
        let style = match &node.kind {
            NodeKind::Document => inherited,
            NodeKind::Text(text) => {
                if inherited.display.is_ruby()
                    && ruby.pair(id, inherited, link, &mut pending, &mut lines, &mut flow)
                {
                    continue;
                }
                lines.text(
                    input.trimmed.visible(id, text),
                    Inline::new(inherited, link),
                    inherited.white_space(),
                    &mut flow,
                );
                continue;
            }
            NodeKind::Element { name, attributes } => {
                let Some(style) = input.styles.get(&id) else {
                    continue;
                };
                if style.display == Display::None {
                    continue;
                }
                if style.display.is_table()
                    && let Some(grid) = tables.get(id)
                {
                    if let Some(probe) = probe {
                        lines.finish(&mut flow, None);
                        lines.widest = lines.widest.max(flow.block.x + grid.nested_width(probe));
                    } else {
                        suspended.push(lines.finish_block(&mut flow, Default::default()));
                        block_style = grid.open(&mut flow, block_style, &mut pending);
                        lines.block_font = block_style.font;
                    }
                    continue;
                }
                if style.display == Display::RubyBase
                    && ruby.pair(id, inherited, link, &mut pending, &mut lines, &mut flow)
                {
                    continue;
                }
                let (owner, id_attr) =
                    links::bind(id, name, attributes, plan.as_ref(), &mut flow.scene);
                link = owner.or(link);
                let ordinal = if let Some(plan) = plan {
                    plan.numbers.get(&id).copied()
                } else {
                    marker::number(
                        style.display,
                        name,
                        attributes,
                        &mut counter,
                        &mut pending,
                        siblings_end,
                    )
                };
                let block = style.display.is_block()
                    || plan.as_ref().is_some_and(|p| p.blocks.contains(&id));
                // Contents passes style and link ownership to children without
                // opening a box or reserving an anchor. Restore image wrapping
                // on exit even when there was no inline fragment to close.
                if !block && style.white_space().wraps() != inherited.white_space().wraps() {
                    pending.push(Visit::RestoreWrap(
                        lines.content_count(),
                        inherited.white_space().wraps(),
                    ));
                }
                let image = (name == "img")
                    .then(|| (input.picture)(id))
                    .flatten()
                    .filter(|p| p.width > 0 && p.height > 0);
                if block {
                    if name == "img" {
                        lines.finish(&mut flow, None);
                        if probe.is_some() {
                            lines.widest = lines
                                .widest
                                .max(table::image_width(&flow, style, attributes, image));
                        }
                        lines.marker = None;
                        picture::block(&mut flow, style, attributes, image, link, ordinal);
                        continue;
                    }
                    suspended.push(lines.finish_block(&mut flow, Default::default()));
                    if probe.is_some() {
                        widths.open(&flow, style, &mut lines);
                    }
                    let dimensions = flow.block.dimensions(style);
                    let (start, child) = BoxStart::open(
                        &mut flow.block,
                        style,
                        &flow.scene,
                        dimensions,
                        node.parent == Some(input.doc.root()) || style.display.is_flow_root(),
                    );
                    let parent = std::mem::replace(&mut flow.block, child);
                    if let Some(number) = ordinal {
                        lines.marker = marker::emit(&mut flow, start.left, style, link, number);
                    }
                    // Tab stops use the enclosing block's font even inside styled spans.
                    pending.push(Visit::Close(start, parent, block_style, link));
                    block_style = style;
                    lines.block_font = style.font;
                    if let Some(anchor) = id_attr {
                        flow.scene
                            .anchors
                            .entry(anchor.clone())
                            .or_insert(flow.block.y);
                    }
                } else if style.display.is_inline() {
                    let edge = InlineBox::new(&mut flow, style, link, id_attr);
                    let marker = ordinal.and_then(|n| marker::inside(edge, n));
                    if name == "img"
                        && let Some(replacement) =
                            Replacement::resolve(edge, attributes, image, &flow)
                    {
                        lines.image(
                            replacement,
                            marker,
                            inherited.white_space().wraps(),
                            &mut flow,
                        );
                        continue;
                    }
                    if edge.needed() {
                        lines.start(edge);
                        pending.push(Visit::End(edge));
                    }
                    if let Some(span) = marker {
                        lines.word_part(span, style.white_space().wraps(), &mut flow);
                    }
                    if name == "img" {
                        if let Some(alt) = attributes.get("alt") {
                            lines.text(
                                alt,
                                Inline::new(style, link),
                                style.white_space(),
                                &mut flow,
                            );
                        }
                        continue;
                    }
                }
                if name == "br" {
                    lines.finish(&mut flow, Some(style.line_height));
                }
                style
            }
            _ => continue,
        };
        Visit::children(&mut pending, &node.children, style, link);
        if let Some(plan) = plan {
            plan.prepend(id, style, &mut pending);
        }
    }
    lines.finish(&mut flow, None);
    (flow, lines.widest)
}
