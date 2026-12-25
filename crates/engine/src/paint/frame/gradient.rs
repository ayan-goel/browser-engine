use super::{Frame, PaintError, Rect, blend};
use crate::css::Linear;

impl Frame {
    pub(crate) fn gradient(
        &mut self,
        visible: Rect,
        bounds: Rect,
        line: Linear,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<(), PaintError> {
        // Anchor samples in the full box. The clip, viewport and band
        // offset must not stretch a partially visible gradient.
        let (columns, rows) = self.cover(visible);
        for y in rows {
            if cancelled() {
                return Err(PaintError::Cancelled);
            }
            let document_y = y + self.top;
            let row = self.row(y, &columns);
            let constant =
                (!line.horizontal).then(|| sample(line, document_y, bounds.y, bounds.height));
            for (x, pixel) in columns.clone().zip(row.as_chunks_mut::<4>().0) {
                blend(
                    pixel,
                    constant.unwrap_or_else(|| sample(line, x, bounds.x, bounds.width)),
                );
            }
        }
        Ok(())
    }
}

pub(super) fn sample(line: Linear, p: usize, start: f64, size: f64) -> [u8; 4] {
    let t = ((p as f64 + 0.5 - start) / size).clamp(0., 1.);
    let a = line.start.to_be_bytes();
    let b = line.end.to_be_bytes();
    // Weight both endpoints by opacity before interpolation. Otherwise a
    // transparent endpoint adds an unintended tint to neighboring pixels.
    let left = f64::from(a[3]) * (1. - t);
    let right = f64::from(b[3]) * t;
    let alpha = left + right;
    if alpha == 0. {
        return [0; 4];
    }
    let channel =
        |i: usize| ((f64::from(a[i]) * left + f64::from(b[i]) * right) / alpha).round() as u8;
    [channel(0), channel(1), channel(2), alpha.round() as u8]
}
