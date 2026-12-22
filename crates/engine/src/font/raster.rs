use super::{
    Bounds, Budget, Font,
    FontError::*,
    Result,
    curve::{self, Pixel},
    scan::Scanner,
};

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
    fn new(b: Bounds, x: f64, scale: f64) -> Result<Self> {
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
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Mask> {
        if cancelled() {
            return Err(Cancelled);
        }
        let run = self.shape(text, px)?;
        let scale = self.scale(px)?;
        let mut budget = Budget::default();
        let mut glyphs = Vec::new();
        let mut bounds = None;
        for glyph in run.glyphs {
            if cancelled() {
                return Err(Cancelled);
            }
            let outline = self.outlines.read(glyph.id, &mut budget)?;
            if let Some(b) = outline.bounds() {
                let rect = Rect::new(b, glyph.x, scale)?;
                bounds = Some(match bounds {
                    Some(previous) => rect.union(previous),
                    None => rect,
                });
                glyphs.push((glyph.x, outline));
            }
        }
        let rect = bounds.unwrap_or_default();
        let (width, height, area) = rect.dimensions()?;
        let mut samples = Vec::new();
        samples.try_reserve_exact(area).map_err(|_| Limit)?;
        samples.resize(area, 0u16);
        let mut scan = Scanner::default();
        for (x, outline) in glyphs {
            if cancelled() {
                return Err(Cancelled);
            }
            let origin = Pixel {
                x: x - f64::from(rect.left),
                y: -f64::from(rect.top),
            };
            for contour in outline.contours() {
                curve::flatten(contour, origin, scale, &mut |a, b| scan.line(a, b))?;
            }
            scan.fill(&mut samples, width)?;
        }
        if cancelled() {
            return Err(Cancelled);
        }
        let mut alpha = Vec::new();
        alpha.try_reserve_exact(area).map_err(|_| Limit)?;
        alpha.extend(
            samples
                .into_iter()
                .map(|s| ((s.count_ones() * 255 + 8) / 16) as u8),
        );
        Ok(Mask {
            left: rect.left,
            top: rect.top,
            width,
            height,
            alpha,
            advance: run.advance,
        })
    }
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
