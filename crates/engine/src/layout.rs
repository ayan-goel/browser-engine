use std::collections::BTreeMap;
use std::ops::Range;

mod bitmap;
pub use bitmap::BitmapRect;
mod curve;
pub use curve::Curve;
pub(crate) use curve::interval;
mod display;
pub use display::{Item, Paint, Rect};
mod effect;
mod flow;
mod lines;
mod shadow;
pub(crate) use effect::ends_inside;
pub use effect::{Case, Effect};
use flow::Flow;
pub use lines::{Lines, Stroke};
pub use shadow::Shadow;
pub(crate) use shadow::Silhouette;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Typeface {
    Serif,
    Mono,
    Sans,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Font {
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub face: Typeface,
}

impl Default for Font {
    fn default() -> Self {
        Self {
            size: 18.,
            bold: false,
            italic: false,
            face: Typeface::Serif,
        }
    }
}

impl Font {
    pub fn is_monospace(self) -> bool {
        self.face == Typeface::Mono
    }
}

#[derive(Clone, Copy, Default)]
struct Style {
    font: Font,
    link: Option<usize>,
    pre: bool,
}

#[derive(Clone, PartialEq)]
pub struct Run {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub font: Font,
    pub link: Option<usize>,
    /// Owned only by runs whose rendering differs from their source.
    pub effect: Option<Box<Effect>>,
}

// A copy lets another thread paint a finished layout while its document
// keeps scrolling. It holds no document handles after placement.
#[derive(Clone, Default, PartialEq)]
pub struct Scene {
    pub items: Vec<Item>,
    pub runs: Vec<Run>,
    pub height: f64,
    pub anchors: BTreeMap<String, f64>,
    pub links: Vec<String>,
    pub(crate) placement: Placement,
}

/// The background of the root or body element, spread over the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canvas {
    pub(crate) left: f64,
    pub color: u32,
    /// Repeats every `width` and `height` CSS pixels from the page's origin.
    pub gradient: Option<crate::css::Linear>,
    /// The first of its other layers, sized by the same tile.
    pub(crate) backdrop: Option<u32>,
    pub width: f64,
    pub height: f64,
}

// A suspended flow embeds its scene by value. Share the vector slot
// between phases so ordinary nesting pays for only one header and tag.
#[derive(Clone, Default, PartialEq)]
pub(crate) enum Placement {
    #[default]
    Empty,
    Pending(Vec<Origin>),
    Fixed(Vec<Range<usize>>),
    Layers(Box<Layers>),
}

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Layers {
    pub fixed: Vec<Range<usize>>,
    pub sticky: Vec<StickyRange>,
    /// Kept here because only a finished document has one, while scenes
    /// also nest by value inside a strict size.
    pub canvas: Option<Canvas>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StickyRange {
    pub items: Range<usize>,
    pub start: f64,
    pub travel: f64,
}

impl Placement {
    pub(crate) fn origins_mut(&mut self) -> &mut Vec<Origin> {
        if matches!(self, Self::Empty) {
            *self = Self::Pending(Vec::new());
        }
        let Self::Pending(points) = self else {
            unreachable!("fixed item ranges require final paint order");
        };
        points
    }

    pub(crate) fn into_origins(self) -> Vec<Origin> {
        match self {
            Self::Empty => Vec::new(),
            Self::Pending(points) => points,
            Self::Fixed(_) | Self::Layers(_) => unreachable!("only provisional scenes can move"),
        }
    }

    /// Call once, after the last range is final.
    pub(crate) fn set_canvas(&mut self, canvas: Canvas) {
        let mut layers = match std::mem::take(self) {
            Self::Layers(layers) => layers,
            Self::Fixed(fixed) => Box::new(Layers {
                fixed,
                ..Layers::default()
            }),
            _ => Box::default(),
        };
        layers.canvas = Some(canvas);
        *self = Self::Layers(layers);
    }

    fn fixed(&self) -> &[Range<usize>] {
        match self {
            Self::Fixed(ranges) => ranges,
            Self::Layers(layers) => &layers.fixed,
            _ => &[],
        }
    }
}

mod origin;
mod pan;
pub(crate) use origin::Origin;

impl std::fmt::Debug for Run {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut run = f.debug_struct("Run");
        run.field("text", &self.text)
            .field("x", &self.x)
            .field("y", &self.y)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("font", &self.font)
            .field("link", &self.link);
        // Ordinary dumps stay comparable with revisions before effects.
        if let Some(effect) = &self.effect {
            run.field("effect", effect);
        }
        run.finish()
    }
}

impl Scene {
    /// The page background, painted below every item and past the end.
    pub(crate) fn canvas(&self) -> Option<&Canvas> {
        match &self.placement {
            Placement::Layers(layers) => layers.canvas.as_ref(),
            _ => None,
        }
    }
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
        if let Placement::Fixed(ranges) = &self.placement {
            scene.field("fixed", ranges);
        } else if let Placement::Layers(layers) = &self.placement {
            // Name each part only where it exists, as earlier dumps do.
            if !layers.sticky.is_empty() {
                scene.field("fixed", &layers.fixed);
                scene.field("sticky", &layers.sticky);
            } else if !layers.fixed.is_empty() {
                scene.field("fixed", &layers.fixed);
            }
            if let Some(canvas) = &layers.canvas {
                scene.field("canvas", canvas);
            }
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
