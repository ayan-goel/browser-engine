use super::{Frame, PaintError, Rect, blend, gradient::sample};
use crate::layout::Paint;

impl Frame {
    pub(crate) fn rounded(
        &mut self,
        visible: Rect,
        bounds: Rect,
        paint: Paint,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<(), PaintError> {
        let (xrange, rows) = self.cover(visible);
        // Work is proportional to visible rows and pixels. Neither a
        // huge declared radius nor an offscreen box allocates a mask.
        for y in rows {
            if cancelled() {
                return Err(PaintError::Cancelled);
            }
            let py = y + self.top;
            for span in paint.spans(bounds, py as f64 + 0.5) {
                let start = xrange.start.max((span.start - 0.5).ceil() as usize);
                let end = xrange.end.min((span.end - 0.5).ceil() as usize);
                if start >= end {
                    continue;
                }
                let row = self.row(y, &(start..end));
                for (x, pixel) in (start..end).zip(row.as_chunks_mut::<4>().0) {
                    let rgba = match paint {
                        Paint::Rounded { color, .. } | Paint::Rim { color, .. } => {
                            color.to_be_bytes()
                        }
                        Paint::RoundedGradient { line, .. } if line.horizontal => {
                            sample(line, x, bounds.x, bounds.width)
                        }
                        Paint::RoundedGradient { line, .. } => {
                            sample(line, py, bounds.y, bounds.height)
                        }
                        _ => unreachable!("only curved paints enter row clipping"),
                    };
                    blend(pixel, rgba);
                }
            }
        }
        Ok(())
    }
}
