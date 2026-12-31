//! Destination clipping and sampling of decoded pixels.
use super::{Frame, Image, PaintError, Rect, resample::Scaled};
use crate::image::Images;
use crate::layout::{Item, Paint};
use crate::paint::visible_box;

impl Frame {
    pub(in crate::paint) fn picture(
        &mut self,
        item: &Item,
        visible: Rect,
        bounds: Rect,
        images: &Images,
    ) -> Result<(), PaintError> {
        let (index, dest) = match item.paint {
            Paint::Image { index } => (index, bounds),
            Paint::FittedImage { index, destination } => {
                // Expand the local offset before adding the page origin.
                // Each scroll band samples the same destination.
                let rect = Rect::from(destination);
                let dest = self.view.project(Rect {
                    x: item.bounds.x + rect.x,
                    y: item.bounds.y + rect.y,
                    ..rect
                })?;
                (index as usize, dest)
            }
            _ => unreachable!("only images are sent to the bitmap sampler"),
        };
        let Some(region) = visible_box(visible, dest) else {
            return Ok(());
        };
        if let Some(drawing) = images.drawing(index) {
            self.drawing(region, dest, drawing, None);
            return Ok(());
        }
        let Some(image) = images.get(index) else {
            // A place held for a picture that could not be decoded.
            let held = images.size(index).is_some();
            return held.then_some(()).ok_or(PaintError::MissingImage);
        };
        self.image(region, dest, image);
        Ok(())
    }

    pub(super) fn image(&mut self, visible: Rect, bounds: Rect, image: &Image) {
        // Sample against the original destination. Renormalizing the clipped
        // rectangle would stretch the remaining image on every scroll.
        let own = (image.width as usize, image.height as usize);
        let shown = (bounds.width, bounds.height);
        let scaled = Scaled::new(image.rgba.as_chunks().0, own, shown);
        self.composite(visible, |x, y| {
            scaled.at(x as f64 + 0.5 - bounds.x, y as f64 + 0.5 - bounds.y)
        });
    }
}
