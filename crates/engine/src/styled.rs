//! Normal flow over a document-scoped map of computed fixture styles.
use crate::css::{Computed, Display, Length, WhiteSpace};
use crate::html::{Document, NodeId, NodeKind};
use crate::layout::{Font, Item, Paint, Rect, Run, Scene};
use std::collections::HashMap;

mod boxes;
mod fragments;
mod inline;
mod lines;
mod links;
mod marker;
mod picture;
mod replacement;
mod trim;
pub use picture::Picture;
#[cfg(test)]
mod tests;

use boxes::{Block, BoxStart};
use inline::{Inline, InlineBox};
use lines::Lines;
use replacement::Replacement;

type Measure<'a> = &'a dyn Fn(&str, Font) -> f64;

struct Flow<'a> {
    block: Block,
    scene: Scene,
    measure: Measure<'a>,
}

enum Visit<'a> {
    Enter(NodeId, &'a Computed, Option<usize>, usize),
    RestoreCounter(Option<marker::Counter>),
    RestoreWrap(usize, bool),
    End(InlineBox<'a>),
    Close(BoxStart, Block, &'a Computed, Option<usize>),
}

pub fn layout(
    doc: &Document,
    styles: &HashMap<NodeId, Computed>,
    width: f64,
    measure: Measure<'_>,
) -> Scene {
    with_images(doc, styles, width, measure, &|_| None)
}

pub fn with_images(
    doc: &Document,
    styles: &HashMap<NodeId, Computed>,
    width: f64,
    measure: Measure<'_>,
    picture: &dyn Fn(NodeId) -> Option<Picture>,
) -> Scene {
    let mut flow = Flow {
        block: Block::viewport(width),
        scene: Scene::default(),
        measure,
    };
    let mut lines = Lines::default();
    let trimmed = trim::TextRanges::collect(doc, styles);
    let mut suspended = Vec::new();
    let root = Computed::default();
    let mut block_style = &root;
    // Keep formatting contexts off the native call stack even at the
    // parser's maximum nesting depth. Reject foreign style handles by lookup.
    let mut counter = None;
    let mut pending = vec![Visit::Enter(doc.root(), &root, None, 0)];
    while let Some(action) = pending.pop() {
        let (id, inherited, mut link, siblings_end) = match action {
            Visit::Enter(id, style, link, end) => (id, style, link, end),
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
                start.close(flow.block, &mut parent, block_style, &mut flow.scene, link);
                block_style = outer;
                lines.block_font = outer.font;
                flow.block = parent;
                continue;
            }
        };
        let Some(node) = doc.get(id) else { continue };
        let style = match &node.kind {
            NodeKind::Document => inherited,
            NodeKind::Text(text) => {
                lines.text(
                    trimmed.visible(id, text),
                    Inline::new(inherited, link),
                    inherited.white_space(),
                    &mut flow,
                );
                continue;
            }
            NodeKind::Element { name, attributes } => {
                let Some(style) = styles.get(&id) else {
                    continue;
                };
                if style.display == Display::None {
                    continue;
                }
                if style.display != Display::Contents && matches!(name.as_str(), "ol" | "ul") {
                    let saved = counter.replace(marker::Counter::reset(name, attributes));
                    pending.push(Visit::RestoreCounter(saved));
                }
                if name == "a"
                    && let Some(target) = attributes.get("href")
                {
                    link = Some(flow.scene.links.len());
                    flow.scene.links.push(target.clone());
                }
                // Contents passes style and link ownership to children without
                // opening a box or reserving an anchor. Restore image wrapping
                // on exit even when there was no inline fragment to close.
                if (style.display.is_inline() || style.display == Display::Contents)
                    && style.white_space().wraps() != inherited.white_space().wraps()
                {
                    pending.push(Visit::RestoreWrap(
                        lines.content_count(),
                        inherited.white_space().wraps(),
                    ));
                }
                let id_attr = attributes.get("id");
                let image = (name == "img")
                    .then(|| picture(id))
                    .flatten()
                    .filter(|p| p.width > 0 && p.height > 0);
                let ordinal = style.display.is_list_item().then(|| {
                    marker::Counter::advance(
                        &mut counter,
                        name,
                        attributes,
                        &mut pending,
                        siblings_end,
                    )
                });
                if style.display.is_block() {
                    if name == "img" {
                        lines.finish(&mut flow, None);
                        lines.marker = None;
                        picture::block(&mut flow, style, attributes, image, link, ordinal);
                        continue;
                    }
                    suspended.push(lines.finish_block(&mut flow, Default::default()));
                    let dimensions = flow.block.dimensions(style);
                    let (start, child) = BoxStart::open(
                        &mut flow.block,
                        style,
                        &flow.scene,
                        dimensions,
                        node.parent == Some(doc.root()) || style.display.is_flow_root(),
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
                    // Reserve IDs in tree order. Only their first owner can
                    // replace the fallback coordinate after line breaking.
                    let anchor = id_attr.filter(|id| !flow.scene.anchors.contains_key(*id));
                    if let Some(id) = anchor {
                        flow.scene.anchors.insert(id.clone(), flow.block.next_y());
                    }
                    let edge = InlineBox {
                        style,
                        link,
                        anchor: anchor.map(String::as_str),
                        basis: flow.block.width,
                    };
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
                        lines.marker(span, style.white_space().wraps(), &mut flow);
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
        let end = pending.len();
        pending.extend(
            node.children
                .iter()
                .rev()
                .map(|&id| Visit::Enter(id, style, link, end)),
        );
    }
    lines.finish(&mut flow, None);
    flow.block.gap();
    flow.scene.height = flow.scene.height.max(flow.block.y);
    links::compact_links(&mut flow.scene);
    flow.scene
}
