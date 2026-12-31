//! Static vector drawings. A drawing becomes filled outlines in its own
//! units once, and paints at any size from those.
mod gradient;
mod matrix;
mod paint;
mod path;
mod read;
mod shapes;
mod stroke;
mod style;
#[cfg(test)]
mod tests;

pub use read::Library;
pub use style::Inherited;

use crate::html::{self, NodeKind};
use gradient::Gradient;
use matrix::Matrix;
use std::sync::Arc;

pub(crate) use paint::Window;

pub(crate) type Point = (f64, f64);
type Contours = Vec<Vec<Point>>;

/// Points of all outlines of one drawing.
const MAX_POINTS: usize = 400_000;
/// Elements read, counting each reuse.
const MAX_NODES: usize = 40_000;
const MAX_DEPTH: usize = 40;

#[derive(Clone)]
enum Ink {
    Solid(u32),
    Gradient(Arc<Gradient>, u8),
}

/// One outline to fill. Strokes arrive here as outlines too.
#[derive(Clone)]
struct Shape {
    contours: Contours,
    even_odd: bool,
    ink: Ink,
    clip: Option<Arc<Clip>>,
}

/// Everything outside these outlines is cut away.
struct Clip {
    contours: Contours,
    even_odd: bool,
    outer: Option<Arc<Clip>>,
}

/// How the drawing meets a box of another shape.
#[derive(Clone, Copy)]
struct Fit {
    stretch: bool,
    slice: bool,
    align: (f64, f64),
}

#[derive(Clone)]
pub struct Drawing {
    width: Option<f64>,
    height: Option<f64>,
    /// Left, top, width and height in the drawing's own units.
    view: Option<[f64; 4]>,
    fit: Fit,
    shapes: Vec<Shape>,
}

impl Drawing {
    /// A whole file. Its scripts, links and pictures are never looked at.
    pub fn file(bytes: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(bytes).ok()?;
        let start = text.find("<svg")?;
        let doc = html::parse([&text.as_bytes()[start..]], None).ok()?;
        let library = Library::new(&doc);
        let mut stack = vec![doc.root()];
        while let Some(id) = stack.pop() {
            let node = doc.get(id)?;
            if matches!(&node.kind, NodeKind::Element { name, .. } if name == "svg") {
                return library.drawing(id, Inherited::default(), &|_| None);
            }
            stack.extend(node.children.iter().rev());
        }
        None
    }

    /// The size in CSS pixels when nothing else decides it.
    pub fn size(&self) -> (f64, f64) {
        let ratio = self.view.map(|[.., w, h]| w / h);
        match (self.width, self.height, ratio) {
            (Some(w), Some(h), _) => (w, h),
            (Some(w), None, Some(r)) => (w, w / r),
            (None, Some(h), Some(r)) => (h * r, h),
            (Some(w), None, None) => (w, 150.),
            (None, Some(h), None) => (300., h),
            (None, None, Some(r)) => (300., 300. / r),
            (None, None, None) => (300., 150.),
        }
    }

    /// Whether the drawing has a size of its own and not only a shape.
    pub fn is_sized(&self) -> bool {
        self.width.is_some() && self.height.is_some()
    }

    /// From the drawing's units to a box of this size at the origin.
    fn place(&self, width: f64, height: f64) -> Matrix {
        let Some([x, y, w, h]) = self.view else {
            let (w, h) = self.size();
            return Matrix::scale(width / w, height / h);
        };
        let (sx, sy) = (width / w, height / h);
        let (sx, sy) = if self.fit.stretch {
            (sx, sy)
        } else {
            let s = if self.fit.slice {
                sx.max(sy)
            } else {
                sx.min(sy)
            };
            (s, s)
        };
        let (ax, ay) = self.fit.align;
        Matrix::translate((width - w * sx) * ax, (height - h * sy) * ay)
            .then_inner(Matrix::scale(sx, sy))
            .then_inner(Matrix::translate(-x, -y))
    }
}
