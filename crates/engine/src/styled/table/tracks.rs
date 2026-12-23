//! Used column geometry and the declared sizes that feed it.
use super::*;

/// Used column widths and left edges in document coordinates.
pub(super) struct Tracks {
    pub widths: Vec<f64>,
    pub starts: Vec<f64>,
}

impl Tracks {
    pub fn new(widths: Vec<f64>, mut x: f64) -> Self {
        let mut starts = Vec::with_capacity(widths.len());
        for width in &widths {
            starts.push(x);
            x += width;
        }
        Self { widths, starts }
    }

    pub fn span(&self, span: Span) -> (f64, f64) {
        (
            self.starts[span.column],
            self.widths[span.range()].iter().sum(),
        )
    }
}

impl Row<'_> {
    pub(super) fn height(&self) -> Option<f64> {
        self.owner.and_then(|o| o.style.height().pixels(None))
    }
}

impl Cell<'_> {
    pub(super) fn decorate(&self, scene: &mut Scene, rect: Rect) {
        if let Some(o) = self.owner {
            let first = scene.items.len();
            boxes::decorate(scene, first, rect, o.style, o.style.border_width, o.link);
        }
    }
}
