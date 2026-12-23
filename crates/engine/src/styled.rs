//! Normal flow over a document-scoped map of computed fixture styles.
use crate::css::{Computed, Display, Length, WhiteSpace};
use crate::html::{Document, NodeId, NodeKind};
use crate::layout::{Font, Item, Paint, Rect, Run, Scene};
use std::collections::HashMap;

mod atomic;
mod boxes;
mod fragments;
mod inline;
mod lines;
mod links;
mod marker;
mod picture;
mod replacement;
mod run_in;
mod traversal;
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
    atomic: atomic::State,
}

impl<'a> Flow<'a> {
    fn new(block: Block, measure: Measure<'a>) -> Self {
        Self {
            block,
            measure,
            scene: Scene::default(),
            atomic: Default::default(),
        }
    }
}

mod visit;
use visit::Visit;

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
    let root = Computed::default();
    let trimmed = trim::TextRanges::collect(doc, styles);
    let mut flow = Flow::new(Block::viewport(width), measure);
    let plan = run_in::Plan::collect(doc, styles, &root, &trimmed, &mut flow.scene);
    let mut layout = Traversal {
        doc,
        styles,
        root: &root,
        trimmed,
        plan,
        picture,
        sizes: Default::default(),
    };
    // One postorder pass supplies intrinsic widths at every depth.
    // Never recursively lay out a child for each ancestor's measurements.
    if layout.plan.is_some()
        && styles
            .values()
            .any(|s| s.display.is_atomic() && s.width() == Length::Auto)
    {
        let mut probe = Flow::new(Block::viewport(0.), measure);
        probe.atomic.probe = Some(Default::default());
        layout.walk(probe);
    }
    let mut scene = layout.walk(flow);
    links::compact_links(&mut scene);
    scene
}

struct Traversal<'a> {
    doc: &'a Document,
    styles: &'a HashMap<NodeId, Computed>,
    root: &'a Computed,
    trimmed: trim::TextRanges,
    plan: Option<run_in::Plan<'a>>,
    picture: &'a dyn Fn(NodeId) -> Option<Picture>,
    sizes: atomic::Sizes,
}
