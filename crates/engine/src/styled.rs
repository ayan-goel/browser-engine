//! Normal flow over a document-scoped map of computed fixture styles.
use crate::css::{Computed, Display, Length, WhiteSpace};
use crate::html::{Document, NodeId, NodeKind};
use crate::layout::{Font, Item, Paint, Rect, Run, Scene};
use std::collections::HashMap;

mod boxes;
mod fragments;
mod inline;
mod lines;
mod picture;
mod replacement;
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
    Enter(NodeId, &'a Computed, Option<usize>),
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
    let mut suspended = Vec::new();
    let root = Computed::default();
    let mut block_style = &root;
    // Keep formatting contexts off the native call stack even at the
    // parser's maximum nesting depth. Reject foreign style handles by lookup.
    let mut pending = vec![Visit::Enter(doc.root(), &root, None)];
    while let Some(action) = pending.pop() {
        let (id, inherited, mut link) = match action {
            Visit::Enter(id, style, link) => (id, style, link),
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
                    text,
                    Inline::new(inherited, link),
                    inherited.white_space,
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
                if name == "a"
                    && let Some(target) = attributes.get("href")
                {
                    link = Some(flow.scene.links.len());
                    flow.scene.links.push(target.clone());
                }
                // Contents passes style and link ownership to children without
                // opening a box or reserving an anchor. Restore image wrapping
                // on exit even when there was no inline fragment to close.
                if matches!(style.display, Display::Inline | Display::Contents)
                    && style.white_space.wraps() != inherited.white_space.wraps()
                {
                    pending.push(Visit::RestoreWrap(
                        lines.content_count(),
                        inherited.white_space.wraps(),
                    ));
                }
                let id_attr = attributes.get("id");
                let image = (name == "img")
                    .then(|| picture(id))
                    .flatten()
                    .filter(|p| p.width > 0 && p.height > 0);
                if style.display == Display::Block {
                    if name == "img" {
                        lines.finish(&mut flow, None);
                        picture::block(&mut flow, style, attributes, image, link);
                        continue;
                    }
                    suspended.push(lines.finish_block(&mut flow, Default::default()));
                    let dimensions = flow.block.dimensions(style);
                    let (start, child) =
                        BoxStart::open(&mut flow.block, style, &flow.scene, dimensions);
                    let parent = std::mem::replace(&mut flow.block, child);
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
                } else if style.display == Display::Inline {
                    // Reserve IDs in tree order. Only their first owner can
                    // replace the fallback coordinate after line breaking.
                    let anchor = id_attr.filter(|id| !flow.scene.anchors.contains_key(*id));
                    if let Some(id) = anchor {
                        flow.scene
                            .anchors
                            .insert(id.clone(), flow.block.y + flow.block.pending);
                    }
                    let edge = InlineBox {
                        style,
                        link,
                        anchor: anchor.map(String::as_str),
                        basis: flow.block.width,
                    };
                    if name == "img"
                        && let Some(replacement) =
                            Replacement::resolve(edge, attributes, image, &flow)
                    {
                        lines.image(replacement, inherited.white_space.wraps(), &mut flow);
                        continue;
                    }
                    if edge.needed() {
                        lines.start(edge);
                        pending.push(Visit::End(edge));
                    }
                    if name == "img" {
                        if let Some(alt) = attributes.get("alt") {
                            lines.text(alt, Inline::new(style, link), style.white_space, &mut flow);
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
        pending.extend(
            node.children
                .iter()
                .rev()
                .map(|&id| Visit::Enter(id, style, link)),
        );
    }
    lines.finish(&mut flow, None);
    flow.block.gap();
    flow.scene.height = flow.scene.height.max(flow.block.y);
    compact_links(&mut flow.scene);
    flow.scene
}

fn compact_links(scene: &mut Scene) {
    // Empty anchors can disappear when whitespace collapses. Allocate focus
    // indices only for links that still have a visible fragment after wrapping.
    let mut indices = vec![None; scene.links.len()];
    for item in &scene.items {
        if let Some(link) = item.link
            && item.visible().width > 0.
            && item.visible().height > 0.
        {
            indices[link] = Some(0);
        }
    }
    for (href, index) in std::mem::take(&mut scene.links)
        .into_iter()
        .zip(&mut indices)
    {
        if index.is_some() {
            *index = Some(scene.links.len());
            scene.links.push(href);
        }
    }
    for item in &mut scene.items {
        item.link = item.link.and_then(|old| indices[old]);
    }
    for run in &mut scene.runs {
        run.link = run.link.and_then(|old| indices[old]);
    }
}
