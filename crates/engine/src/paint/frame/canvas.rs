use super::{Frame, PaintError, Rect, blend, gradient};
use crate::image::Images;
use crate::layout::{Canvas, Curve, Paint};

impl Frame {
    /// Cover every pixel of the frame, below the end of the page as well.
    pub(crate) fn canvas(
        &mut self,
        canvas: &Canvas,
        images: &Images,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<(), PaintError> {
        if canvas.color & 255 != 0 {
            self.fill(self.viewport, canvas.color);
        }
        let line = canvas.gradient;
        if line.is_none() && canvas.backdrop.is_none() {
            return Ok(());
        }
        let tile = self.view.project(Rect {
            x: canvas.left,
            width: canvas.width,
            height: canvas.height,
            ..Rect::default()
        })?;
        if tile.width <= 0. || tile.height <= 0. {
            return Ok(());
        }
        if let Some(first) = canvas.backdrop {
            let paint = Paint::Backdrop {
                first,
                curve: Curve::new(0., 0.),
                scale: 1.,
                border: [0; 4],
            };
            // Tiles start at the root box and go on past its end.
            self.backdrops(self.viewport, tile, paint, first, images)?;
        }
        let Some(line) = line else {
            return Ok(());
        };
        // One sample per pixel or row whatever the tile's size, so a tiny
        // page cannot ask for many tiles. Only a repeat past the end wraps.
        let start = |p: usize, origin: f64, size: f64| {
            origin + ((p as f64 + 0.5 - origin) / size).floor() * size
        };
        // Only one color lies beneath, so every row of a horizontal gradient
        // is the same and every row of a vertical one has a single color.
        // Mixing each pixel would spend most of a dense frame's fuel here.
        let columns = 0..self.view.width;
        let stride = columns.len() * 4;
        for y in 0..self.view.height {
            if cancelled() {
                return Err(PaintError::Cancelled);
            }
            if line.horizontal && y > 0 {
                self.pixels.copy_within(..stride, y * stride);
                continue;
            }
            let row = y + self.top;
            let pixels = self.row(y, &columns).chunks_exact_mut(4);
            if line.horizontal {
                for (x, pixel) in columns.clone().zip(pixels) {
                    let begin = start(x, tile.x, tile.width);
                    blend(pixel, gradient::sample(line, x, begin, tile.width));
                }
            } else {
                let begin = start(row, tile.y, tile.height);
                let color = gradient::sample(line, row, begin, tile.height);
                let mut mixed = [255; 4];
                for (n, pixel) in pixels.enumerate() {
                    if n == 0 {
                        blend(pixel, color);
                        mixed.copy_from_slice(pixel);
                    } else {
                        pixel.copy_from_slice(&mixed);
                    }
                }
            }
        }
        Ok(())
    }
}
