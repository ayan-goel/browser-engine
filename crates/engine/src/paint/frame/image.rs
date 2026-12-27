//! Destination clipping and nearest-neighbor sampling of decoded pixels.
use super::{Frame, Image, PaintError, Rect};
use crate::layout::{Item, Paint};
use crate::paint::visible_box;

impl Frame {
    pub(in crate::paint) fn picture(
        &mut self,
        item: &Item,
        visible: Rect,
        bounds: Rect,
        image: &Image,
    ) -> Result<(), PaintError> {
        if let Paint::FittedImage { destination, .. } = item.paint {
            // Project once from the box origin. A clipped band must
            // sample the same source pixels as a full-page paint.
            let dest = self.view.project(Rect {
                x: item.bounds.x + destination.x,
                y: item.bounds.y + destination.y,
                ..destination
            })?;
            if let Some(region) = visible_box(visible, dest) {
                self.image(region, dest, image);
            }
        } else {
            self.image(visible, bounds, image);
        }
        Ok(())
    }

    pub(super) fn image(&mut self, visible: Rect, bounds: Rect, image: &Image) {
        // Sample against the original destination. Renormalizing the clipped
        // rectangle would stretch the remaining image on every scroll.
        let source = |p: usize, start: f64, length: f64, n: u32| {
            let unit = (p as f64 + 0.5 - start) / length;
            ((unit * f64::from(n)) as usize).min(n as usize - 1)
        };
        let (pixels, _) = image.rgba.as_chunks::<4>();
        self.composite(visible, |x, y| {
            let i = source(x, bounds.x, bounds.width, image.width);
            let j = source(y, bounds.y, bounds.height, image.height);
            pixels[j * image.width as usize + i]
        });
    }
}
