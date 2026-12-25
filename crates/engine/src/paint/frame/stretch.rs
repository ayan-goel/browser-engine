use super::*;

impl Frame {
    pub(crate) fn stretch_mask(
        &mut self,
        clip: Rect,
        mask: &Mask,
        (x, baseline): (f64, f64),
        style: &crate::paint::text::Style,
        cancelled: &mut dyn FnMut() -> bool,
    ) -> Result<(), PaintError> {
        let stretch = style.stretch;
        if mask.width == 0 || mask.height == 0 {
            return Ok(());
        }
        let ink = Rect {
            x: x + f64::from(mask.left) * stretch,
            y: baseline + f64::from(mask.top),
            width: mask.width as f64 * stretch,
            height: mask.height as f64,
        };
        // Sample the cached coverage at destination pixel centers. Reuse
        // the same bounded mask for different widths and clipped bands.
        let [r, g, b, a] = style.color.to_be_bytes();
        let (columns, rows) = self.cover(ink.intersect(clip));
        for y in rows {
            if cancelled() {
                return Err(PaintError::Cancelled);
            }
            let row = ((y + self.top) as f64 - ink.y) as usize;
            let start = row.min(mask.height - 1) * mask.width;
            let pixels = self.row(y, &columns);
            for (x, dst) in columns.clone().zip(pixels.as_chunks_mut::<4>().0) {
                let col = ((x as f64 + 0.5 - ink.x) / stretch) as usize;
                let coverage = mask.alpha[start + col.min(mask.width - 1)];
                let alpha = (u16::from(a) * u16::from(coverage) + 127) / 255;
                blend(dst, [r, g, b, alpha as u8]);
            }
        }
        Ok(())
    }
}
