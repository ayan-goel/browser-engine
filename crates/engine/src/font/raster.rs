use super::{
    Bounds, Font,
    FontError::*,
    Result, Spacing,
    shapes::{Shape, Shapes, Work},
};
use std::sync::Arc;

#[derive(Debug, PartialEq)]
pub struct Mask {
    /// Signed pixel offsets from the run's baseline origin, right and down.
    pub left: i32,
    pub top: i32,
    pub width: usize,
    pub height: usize,
    /// Row-major coverage, one byte per pixel from transparent to opaque.
    pub alpha: Vec<u8>,
    /// Includes whitespace even when there is no ink.
    pub advance: f64,
}

#[derive(Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl Rect {
    fn new(b: &Bounds, x: f64, scale: f64) -> Result<Self> {
        // Reserve signed headroom for differences and 4x sample positions.
        // Corrupt advances can place even a small glyph far from the origin.
        if x.abs() > 134_217_728. {
            return Err(Limit);
        }
        Ok(Self {
            left: (x + b.x_min * scale).floor() as i32,
            right: (x + b.x_max * scale).ceil() as i32,
            top: (-b.y_max * scale).floor() as i32,
            bottom: (-b.y_min * scale).ceil() as i32,
        })
    }

    fn union(self, b: Self) -> Self {
        Self {
            left: self.left.min(b.left),
            top: self.top.min(b.top),
            right: self.right.max(b.right),
            bottom: self.bottom.max(b.bottom),
        }
    }

    fn dimensions(&self) -> Result<(usize, usize, usize)> {
        let width = (self.right - self.left) as usize;
        let height = (self.bottom - self.top) as usize;
        let area = width.checked_mul(height).ok_or(Limit)?;
        // Two bytes of temporary coverage and one output byte per pixel.
        if area > 4_194_304 {
            return Err(Limit);
        }
        Ok((width, height, area))
    }
}

impl Font<'_> {
    pub fn rasterize(&self, text: &str, px: f64) -> Result<Mask> {
        self.rasterize_with_cancel(text, px, || false)
    }

    /// Check for superseded work between glyphs. Never return a partial mask.
    pub fn rasterize_with_cancel(
        &self,
        text: &str,
        px: f64,
        cancelled: impl FnMut() -> bool,
    ) -> Result<Mask> {
        self.rasterize_cached(0, &mut Shapes::default(), text, px, cancelled)
    }

    /// The face number separates fonts that share one cache.
    pub(crate) fn rasterize_cached(
        &self,
        face: usize,
        shapes: &mut Shapes,
        text: &str,
        px: f64,
        cancelled: impl FnMut() -> bool,
    ) -> Result<Mask> {
        self.rasterize_spaced(face, shapes, text, px, Spacing::default(), cancelled)
    }

    /// Spacing uses the same physical pixels as the font size.
    pub(crate) fn rasterize_spaced(
        &self,
        face: usize,
        shapes: &mut Shapes,
        text: &str,
        px: f64,
        spacing: Spacing,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Mask> {
        if cancelled() {
            return Err(Cancelled);
        }
        let mut run = self.shape(text, px)?;
        if spacing != Spacing::default() {
            spacing.apply(text, &mut run);
        }
        let scale = self.scale(px)?;
        render(run.glyphs, run.advance, scale, cancelled, |glyph, work| {
            let shape = shapes.get(self, face, px, glyph.id, scale, work)?;
            Ok((glyph.x, shape))
        })
    }
}

// The caller chooses how to position and load each shape. Both paths
// spend one set of outline and scan budgets, including overlapping ink.
pub(super) fn render<G>(
    run: impl IntoIterator<Item = G>,
    advance: f64,
    scale: f64,
    mut cancelled: impl FnMut() -> bool,
    mut load: impl FnMut(G, &mut Work) -> Result<(f64, Arc<Shape>)>,
) -> Result<Mask> {
    let mut work = Work::default();
    let mut glyphs = Vec::new();
    let mut bounds = None;
    for glyph in run {
        if cancelled() {
            return Err(Cancelled);
        }
        let (x, shape) = load(glyph, &mut work)?;
        if let Some(b) = &shape.bounds {
            let rect = Rect::new(b, x, scale)?;
            bounds = Some(match bounds {
                Some(previous) => rect.union(previous),
                None => rect,
            });
            glyphs.push((x, shape));
        }
    }
    let rect = bounds.unwrap_or_default();
    let (width, height, area) = rect.dimensions()?;
    let mut samples = Vec::new();
    samples.try_reserve_exact(area).map_err(|_| Limit)?;
    samples.resize(area, 0u16);
    for (x, shape) in glyphs {
        if cancelled() {
            return Err(Cancelled);
        }
        let origin = x - f64::from(rect.left);
        let top = (shape.top - rect.top) as usize;
        work.scan
            .fill(&shape.spans, origin, top, &mut samples, width)?;
    }
    if cancelled() {
        return Err(Cancelled);
    }
    Ok(Mask {
        left: rect.left,
        top: rect.top,
        width,
        height,
        alpha: coverage(&samples)?,
        advance,
    })
}

fn coverage(samples: &[u16]) -> Result<Vec<u8>> {
    let mut alpha = Vec::new();
    alpha.try_reserve_exact(samples.len()).map_err(|_| Limit)?;
    alpha.resize(samples.len(), 0);
    // Most of a line of text is empty, so test four pixels at a time.
    for (alpha, samples) in alpha.chunks_mut(4).zip(samples.chunks(4)) {
        if samples.iter().fold(0, |all, s| all | s) != 0 {
            for (alpha, s) in alpha.iter_mut().zip(samples) {
                *alpha = ((s.count_ones() * 255 + 8) / 16) as u8;
            }
        }
    }
    Ok(alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_area_before_allocating_samples() {
        for right in [4_194_303, 4_194_304, 4_194_305] {
            let rect = Rect {
                right,
                bottom: 1,
                ..Rect::default()
            };
            assert_eq!(rect.dimensions().is_ok(), right <= 4_194_304);
        }
    }
}
