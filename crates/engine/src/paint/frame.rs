mod canvas;
mod gradient;
mod rounded;
mod shadow;
mod stretch;
use super::{PaintError, Rect, View};
use crate::font::Mask;
use crate::image::Image;
use std::ops::Range;

pub(super) struct Frame {
    pub view: View,
    /// First document row stored in the buffer. Geometry stays in document
    /// rows until a pixel is addressed, so every window rounds alike.
    top: usize,
    viewport: Rect,
    pub pixels: Vec<u8>,
    shadows: shadow::Budget,
}

impl View {
    fn byte_len(self) -> Result<usize, PaintError> {
        if self.width == 0
            || self.height == 0
            || !self.scale.is_finite()
            || self.scale <= 0.
            || !self.scroll.is_finite()
            || self.scroll < 0.
        {
            return Err(PaintError::InvalidView);
        }
        // Bound a single backing buffer to 128 MiB, including when the
        // caller supplies dimensions that would overflow their product.
        let pixels = self
            .width
            .checked_mul(self.height)
            .filter(|&n| n <= 32 * 1024 * 1024)
            .ok_or(PaintError::Limit)?;
        Ok(pixels * 4)
    }

    pub(super) fn project(self, css: Rect) -> Result<Rect, PaintError> {
        let rect = Rect {
            x: css.x * self.scale,
            y: (css.y - self.scroll) * self.scale,
            width: css.width * self.scale,
            height: css.height * self.scale,
        };
        if rect.width < 0.
            || rect.height < 0.
            || !(rect.x + rect.width).is_finite()
            || !(rect.y + rect.height).is_finite()
        {
            return Err(PaintError::InvalidGeometry);
        }
        Ok(rect)
    }
}

impl Frame {
    pub fn new(view: View, top: usize) -> Result<Self, PaintError> {
        let size = view.byte_len()?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(size)
            .map_err(|_| PaintError::Limit)?;
        pixels.resize(size, 255);
        // Long lists share the same physical window even as item clips vary.
        // Keep one rectangle per frame so a new scroll or band starts fresh.
        let viewport = Rect {
            y: top as f64,
            width: view.width as f64,
            height: view.height as f64,
            ..Rect::default()
        };
        Ok(Self {
            view,
            top,
            viewport,
            pixels,
            shadows: shadow::Budget::new(view.scale),
        })
    }

    pub fn clip(&self, clip: Option<Rect>) -> Result<Option<Rect>, PaintError> {
        // A validated view is nonempty. Only explicit clips can suppress
        // item validation, and the clip itself must be valid first.
        let Some(rect) = clip else {
            return Ok(Some(self.viewport));
        };
        let visible = self.viewport.intersect(self.view.project(rect)?);
        Ok((visible.width > 0. && visible.height > 0.).then_some(visible))
    }

    /// Pixel columns and buffer rows whose centers a rectangle covers.
    pub fn cover(&self, rect: Rect) -> (Range<usize>, Range<usize>) {
        // Half-open pixel-center coverage assigns a shared edge to exactly
        // one tile. Clamp after rounding to keep even fractional clips safe.
        let edge = |v: f64| (v - 0.5).ceil() as usize;
        let right = edge(rect.x + rect.width).min(self.view.width);
        let bottom = edge(rect.y + rect.height).min(self.top + self.view.height);
        let left = edge(rect.x).min(right);
        let top = edge(rect.y).max(self.top);
        let bottom = bottom.max(top);
        (left..right, top - self.top..bottom - self.top)
    }

    pub fn row(&mut self, y: usize, columns: &Range<usize>) -> &mut [u8] {
        let start = y * self.view.width;
        &mut self.pixels[(start + columns.start) * 4..(start + columns.end) * 4]
    }

    fn composite(&mut self, rect: Rect, sample: impl Fn(usize, usize) -> [u8; 4]) {
        let (columns, rows) = self.cover(rect);
        for y in rows {
            let document = y + self.top;
            let row = self.row(y, &columns);
            for (x, pixel) in columns.clone().zip(row.as_chunks_mut::<4>().0) {
                blend(pixel, sample(x, document));
            }
        }
    }

    pub fn fill(&mut self, rect: Rect, color: u32) {
        let rgba = color.to_be_bytes();
        if rgba[3] != 255 {
            return self.composite(rect, |_, _| rgba);
        }
        // Page and block backgrounds cover most pixels several times. Paint
        // one opaque row and copy it instead of blending every pixel.
        let (columns, rows) = self.cover(rect);
        if columns.is_empty() || rows.is_empty() {
            return;
        }
        let first = (rows.start * self.view.width + columns.start) * 4;
        let length = columns.len() * 4;
        for pixel in self.row(rows.start, &columns).as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&rgba);
        }
        for y in rows.skip(1) {
            let start = (y * self.view.width + columns.start) * 4;
            self.pixels.copy_within(first..first + length, start);
        }
    }

    pub fn image(&mut self, visible: Rect, bounds: Rect, image: &Image) {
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

    pub fn ring(&mut self, visible: Rect, bounds: Rect) {
        let size = (2. * self.view.scale).max(1.);
        self.composite(visible, |x, y| {
            let dx = x as f64 + 0.5 - bounds.x;
            let dy = y as f64 + 0.5 - bounds.y;
            if dx.min(bounds.width - dx).min(dy).min(bounds.height - dy) < size {
                [0, 92, 209, 255]
            } else {
                [0; 4]
            }
        });
    }

    pub fn mask(&mut self, clip: Rect, mask: &Mask, x: f64, baseline: f64, color: u32) {
        let ink = Rect {
            x: x + f64::from(mask.left),
            y: baseline + f64::from(mask.top),
            width: mask.width as f64,
            height: mask.height as f64,
        };
        // Text snaps to whole pixels, so mask columns and rows differ from
        // frame positions by integers only.
        let (columns, rows) = self.cover(ink.intersect(clip));
        if columns.is_empty() {
            return;
        }
        let [r, g, b, a] = color.to_be_bytes();
        let left = (columns.start as f64 - ink.x) as usize;
        for y in rows {
            let line = ((y + self.top) as f64 - ink.y) as usize * mask.width + left;
            let alpha = &mask.alpha[line..line + columns.len()];
            let row = self.row(y, &columns);
            for (pixel, &coverage) in row.as_chunks_mut::<4>().0.iter_mut().zip(alpha) {
                if coverage != 0 {
                    let alpha = (u16::from(a) * u16::from(coverage) + 127) / 255;
                    blend(pixel, [r, g, b, alpha as u8]);
                }
            }
        }
    }
}

fn blend(pixel: &mut [u8], rgba: [u8; 4]) {
    let alpha = u16::from(rgba[3]);
    if alpha == 255 {
        pixel.copy_from_slice(&rgba);
    } else if alpha != 0 {
        // The white destination starts opaque and source-over keeps it so.
        // Round once per color channel in the fixture's encoded RGB space.
        for (dst, src) in pixel[..3].iter_mut().zip(rgba) {
            *dst = ((u16::from(src) * alpha + u16::from(*dst) * (255 - alpha) + 127) / 255) as u8;
        }
    }
}

#[cfg(test)]
#[test]
fn frame_limit_is_checked_before_allocating() {
    let base = super::tests::viewport(1, 1);
    for n in [33_554_431, 33_554_432, 33_554_433] {
        assert_eq!(
            View { width: n, ..base }.byte_len().is_ok(),
            n <= 33_554_432
        );
    }
}

#[cfg(test)]
#[test]
fn image_source_over_keeps_the_frame_opaque() {
    let mut frame = Frame::new(super::tests::viewport(3, 1), 0).unwrap();
    let bounds = super::tests::rect(0., 0., 3., 1.);
    frame.fill(bounds, 0xff0000ff);
    let image = Image {
        width: 3,
        height: 1,
        rgba: vec![0, 0, 255, 0, 0, 0, 255, 128, 0, 0, 255, 255],
    };
    frame.image(bounds, bounds, &image);
    assert_eq!(
        frame.pixels,
        [255, 0, 0, 255, 127, 0, 128, 255, 0, 0, 255, 255]
    );
}
