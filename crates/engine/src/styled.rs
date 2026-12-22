//! Normal flow over a document-scoped map of computed fixture styles.
use crate::css::{Computed, Display, Length};
use crate::html::{Document, NodeId, NodeKind};
use crate::layout::{Font, Item, Paint, Rect, Run, Scene};
use std::collections::HashMap;

mod boxes;
mod lines;
mod picture;
pub use picture::Picture;
#[cfg(test)]
mod tests;

use boxes::{Block, BoxStart};
use lines::{Inline, Lines};

type Measure<'a> = &'a dyn Fn(&str, Font) -> f64;

struct Flow<'a> {
    block: Block,
    scene: Scene,
    measure: Measure<'a>,
}

enum Visit<'a> {
    Enter(NodeId, &'a Computed, Option<usize>),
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
    let root = Computed::default();
    // Keep formatting contexts off the native call stack even at the
    // parser's maximum nesting depth. Reject foreign style handles by lookup.
    let mut pending = vec![Visit::Enter(doc.root(), &root, None)];
    while let Some(action) = pending.pop() {
        let (id, inherited, mut link) = match action {
            Visit::Enter(id, style, link) => (id, style, link),
            Visit::Close(start, mut parent, style, link) => {
                lines.finish(&mut flow, None);
                start.close(flow.block, &mut parent, style, &mut flow.scene, link);
                flow.block = parent;
                continue;
            }
        };
        let Some(node) = doc.get(id) else { continue };
        let style = match &node.kind {
            NodeKind::Document => inherited,
            NodeKind::Text(text) => {
                lines.text(text, Inline::new(inherited, link), inherited.pre, &mut flow);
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
                if name == "img" {
                    let inline = Inline::new(style, link);
                    if style.display == Display::Block {
                        lines.finish(&mut flow, None);
                    }
                    if let Some(image) = picture(id).filter(|p| p.width > 0 && p.height > 0) {
                        let size = image.size(style, attributes, &flow.block);
                        lines.image(image.index, size, inline, &mut flow);
                    } else if let Some(alt) = attributes.get("alt") {
                        lines.text(alt, inline, style.pre, &mut flow);
                    }
                    if style.display == Display::Block {
                        lines.finish(&mut flow, None);
                    }
                    continue;
                }
                if style.display == Display::Block {
                    lines.finish(&mut flow, None);
                    let (start, child) = BoxStart::open(&mut flow.block, style, &flow.scene);
                    let parent = std::mem::replace(&mut flow.block, child);
                    pending.push(Visit::Close(start, parent, style, link));
                }
                if let Some(anchor) = attributes.get("id") {
                    flow.scene
                        .anchors
                        .entry(anchor.clone())
                        .or_insert(flow.block.y);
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
