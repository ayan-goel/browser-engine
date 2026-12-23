use std::collections::BTreeMap;

mod display;
pub use display::{Item, Paint, Rect};
mod flow;
use flow::Flow;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Font {
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub mono: bool,
}

impl Default for Font {
    fn default() -> Self {
        Self {
            size: 18.,
            bold: false,
            italic: false,
            mono: false,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Style {
    font: Font,
    link: Option<usize>,
    pre: bool,
}

#[derive(Debug, PartialEq)]
pub struct Run {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub font: Font,
    pub link: Option<usize>,
}

#[derive(Default, PartialEq)]
pub struct Scene {
    pub items: Vec<Item>,
    pub runs: Vec<Run>,
    pub height: f64,
    pub anchors: BTreeMap<String, f64>,
    pub links: Vec<String>,
    pub(crate) origins: Vec<Origin>,
    pub(crate) fixed: Vec<std::ops::Range<usize>>,
}

// Static origins move with provisional child scenes. Only the fixed
// item ranges survive placement, so a finished scene holds no DOM handles.
#[derive(Debug, PartialEq)]
pub(crate) struct Origin {
    pub id: crate::html::NodeId,
    pub link: Option<usize>,
    pub x: f64,
    pub y: f64,
}

impl std::fmt::Debug for Scene {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Keep ordinary scene dumps comparable to existing replay evidence.
        let mut scene = f.debug_struct("Scene");
        scene
            .field("items", &self.items)
            .field("runs", &self.runs)
            .field("height", &self.height)
            .field("anchors", &self.anchors)
            .field("links", &self.links);
        if !self.fixed.is_empty() {
            scene.field("fixed", &self.fixed);
        }
        scene.finish()
    }
}

#[cfg(test)]
mod flow_tests;

#[cfg(test)]
mod reader_tests;

mod tree;

pub fn layout(
    doc: &crate::html::Document,
    width: f64,
    measure: &dyn Fn(&str, Font) -> f64,
) -> Scene {
    let mut flow = Flow::new(width, measure);
    flow.visit(doc, doc.root(), Style::default(), None);
    flow.finish()
}
