//! Used column geometry and the declared sizes that feed it.
use super::*;

/// Used column widths and left edges in document coordinates.
pub(super) struct Tracks {
    pub widths: Vec<f64>,
    pub starts: Vec<f64>,
    gap: f64,
}

impl Tracks {
    pub fn new(widths: Vec<f64>, mut x: f64, gap: f64) -> Self {
        let mut starts = Vec::with_capacity(widths.len());
        for width in &widths {
            x += gap;
            starts.push(x);
            x += width;
        }
        Self {
            widths,
            starts,
            gap,
        }
    }

    /// Left edge and width, including any spacing inside the range.
    pub fn band(&self, range: std::ops::Range<usize>) -> (f64, f64) {
        let inner = self.gap * range.len().saturating_sub(1) as f64;
        let start = self.starts[range.start];
        (start, self.widths[range].iter().sum::<f64>() + inner)
    }
}

impl Row<'_> {
    pub(super) fn height(&self) -> Option<f64> {
        self.owner.and_then(|o| o.style.height().pixels(None))
    }
}

impl Cell<'_> {
    pub(super) fn decorate(&self, scene: &mut Scene, rect: Rect, border: Edges<f64>) {
        if let Some(o) = self.owner {
            let first = scene.items.len();
            boxes::decorate(scene, first, rect, o.style, border, o.link);
        }
    }
}
