use serde::Serialize;
use std::collections::BTreeMap;

mod flow;
use flow::Flow;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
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

#[derive(Debug, Serialize)]
pub struct Run {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub font: Font,
    pub link: Option<usize>,
}

#[derive(Default, Debug, Serialize)]
pub struct Scene {
    pub runs: Vec<Run>,
    pub height: f64,
    pub anchors: BTreeMap<String, f64>,
    pub links: Vec<String>,
}

impl Scene {
    /// Coordinates are in document points after the host's viewport clip.
    pub fn hit_test(&self, x: f64, y: f64) -> Option<usize> {
        // Inspect the topmost painted fragment, including non-links that obscure a link.
        self.runs
            .iter()
            .rev()
            .find(|r| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height)
            .and_then(|r| r.link)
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
