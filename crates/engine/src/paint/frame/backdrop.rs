//! Layers of pictures and gradients behind one box.
use super::{Frame, PaintError, Rect, blend, resample::Scaled};
use crate::css::{Area, Backdrop, Fill, Offset, Shade, Size, Tiling};
use crate::image::Images;
use crate::layout::{Paint, interval};
use crate::svg::{Drawing, Window};

/// A drawing repeated many times is drawn once and then copied.
const MAX_TILE: f64 = 4_194_304.;

/// Where the tiles lie along one axis, in device pixels.
#[derive(Clone, Copy)]
struct Track {
    start: f64,
    size: f64,
    /// Zero for a single tile.
    step: f64,
}

impl Track {
    /// Distance into the tile below this pixel, if one covers it.
    fn within(self, pixel: usize) -> Option<f64> {
        let mut at = pixel as f64 + 0.5 - self.start;
        if self.step > 0. {
            at = at.rem_euclid(self.step);
        }
        (at >= 0. && at < self.size).then_some(at)
    }
}

enum Ink<'a> {
    Shade(Shade),
    Pixels(Scaled<'a>),
}

fn sides(
    size: Size<Offset>,
    natural: Option<(f64, f64)>,
    area: (f64, f64),
    zoom: f64,
) -> (f64, f64) {
    // A gradient has no size and fills whatever it is given.
    let whole = natural.map_or(area, |(w, h)| (w * zoom, h * zoom));
    let scaled = |factor: f64| (whole.0 * factor, whole.1 * factor);
    let (across, along) = (area.0 / whole.0, area.1 / whole.1);
    match size {
        Size::Auto => whole,
        Size::Cover => scaled(across.max(along)),
        Size::Contain => scaled(across.min(along)),
        Size::Sides([w, h]) => {
            let w = w.map(|w| w.scaled(area.0, zoom));
            let h = h.map(|h| h.scaled(area.1, zoom));
            match (w, h) {
                (Some(w), Some(h)) => (w, h),
                (Some(w), None) if natural.is_some() => (w, whole.1 * w / whole.0),
                (None, Some(h)) if natural.is_some() => (whole.0 * h / whole.1, h),
                (w, h) => (w.unwrap_or(whole.0), h.unwrap_or(whole.1)),
            }
        }
    }
}

fn track(repeat: Tiling, start: f64, area: f64, tile: f64, offset: f64) -> Track {
    let mut track = Track {
        start: start + offset,
        size: tile,
        step: tile,
    };
    match repeat {
        Tiling::Tile => {}
        Tiling::Once => track.step = 0.,
        Tiling::Round => {
            track.size = area / (area / tile).round().max(1.);
            track.step = track.size;
        }
        Tiling::Space => {
            let count = (area / tile).floor();
            if count >= 2. {
                track.start = start;
                track.step = tile + (area - tile * count) / (count - 1.);
            } else {
                track.step = 0.;
            }
        }
    }
    track
}

impl Frame {
    /// Paint the layers that start at `first`, the lowest one first.
    pub(crate) fn backdrops(
        &mut self,
        visible: Rect,
        bounds: Rect,
        paint: Paint,
        first: u32,
        images: &Images,
    ) -> Result<(), PaintError> {
        let mut index = first;
        loop {
            let layer = images.backdrop(index).ok_or(PaintError::MissingImage)?;
            self.layer(visible, bounds, paint, layer, images)?;
            if layer.more == 0 {
                return Ok(());
            }
            index += 1;
        }
    }

    fn layer(
        &mut self,
        visible: Rect,
        bounds: Rect,
        paint: Paint,
        layer: &Backdrop,
        images: &Images,
    ) -> Result<(), PaintError> {
        let Paint::Backdrop {
            curve,
            scale,
            border,
            ..
        } = paint
        else {
            unreachable!("only layered paint gets here");
        };
        let zoom = self.view.scale * f64::from(scale);
        let area = |kind: Area| {
            if kind == Area::Border {
                return bounds;
            }
            let [top, right, bottom, left] = border.map(|n| f64::from(n) * zoom);
            Rect {
                x: bounds.x + left,
                y: bounds.y + top,
                width: (bounds.width - left - right).max(0.),
                height: (bounds.height - top - bottom).max(0.),
            }
        };
        let origin = area(layer.origin);
        // The canvas paints past its own box, which has no border.
        let visible = match layer.clip {
            Area::Border => visible,
            clip => visible.intersect(area(clip)),
        };
        let natural = match layer.fill {
            Fill::Picture(index) => Some(images.size(index).ok_or(PaintError::MissingImage)?),
            Fill::Ramp(_) => None,
        };
        // A drawing that has a shape but no size fits inside the box.
        let shape = matches!(layer.fill, Fill::Picture(index)
            if images.drawing(index).is_some_and(|d| !d.is_sized()));
        let size = match layer.size {
            Size::Auto if shape => Size::Contain,
            size => size,
        };
        let (w, h) = sides(size, natural, (origin.width, origin.height), zoom);
        if !(w > 0. && h > 0. && w.is_finite() && h.is_finite()) || visible.width <= 0. {
            return Ok(());
        }
        // Less than a pixel would only make noise.
        let (w, h) = (w.max(1.), h.max(1.));
        let [px, py] = layer.position;
        let columns = track(
            layer.repeat[0],
            origin.x,
            origin.width,
            w,
            px.scaled(origin.width - w, zoom),
        );
        let rows = track(
            layer.repeat[1],
            origin.y,
            origin.height,
            h,
            py.scaled(origin.height - h, zoom),
        );
        let size = (columns.size, rows.size);
        let axes = curve.axes(bounds);
        let sharp = axes == [0., 0.];
        let single = columns.step == 0. && rows.step == 0.;
        let tile = Rect {
            x: columns.start,
            y: rows.start,
            width: size.0,
            height: size.1,
        };
        let mut whole = Vec::new();
        let ink = match &layer.fill {
            Fill::Ramp(ramp) => Ink::Shade(ramp.shade(size, zoom)),
            Fill::Picture(index) => match images.drawing(*index) {
                Some(drawing) if sharp && (single || size.0 * size.1 > MAX_TILE) => {
                    let region = visible.intersect(tile);
                    self.drawing(region, tile, drawing, layer.tint);
                    return Ok(());
                }
                Some(drawing) => {
                    let (w, h) = (size.0.round().max(1.), size.1.round().max(1.));
                    if w * h > MAX_TILE {
                        return Ok(());
                    }
                    whole = tiled(drawing, w as usize, h as usize);
                    Ink::Pixels(Scaled::new(&whole, (w as usize, h as usize), size))
                }
                None => {
                    // Measured above, so an empty place is the only reason.
                    let Some(image) = images.get(*index) else {
                        return Ok(());
                    };
                    let own = (image.width as usize, image.height as usize);
                    Ink::Pixels(Scaled::new(image.rgba.as_chunks().0, own, size))
                }
            },
        };
        let (xs, ys) = self.cover(visible);
        for y in ys {
            let line = y + self.top;
            let Some(down) = rows.within(line) else {
                continue;
            };
            let mut span = xs.clone();
            if !sharp {
                let inside = interval(bounds, axes, line as f64 + 0.5);
                span.start = span.start.max((inside.start - 0.5).ceil().max(0.) as usize);
                span.end = span.end.min((inside.end - 0.5).ceil().max(0.) as usize);
            }
            if span.is_empty() {
                continue;
            }
            let row = self.row(y, &span);
            for (x, pixel) in span.zip(row.chunks_exact_mut(4)) {
                let Some(across) = columns.within(x) else {
                    continue;
                };
                let mut rgba = match &ink {
                    Ink::Shade(shade) => shade.color(across, down),
                    Ink::Pixels(pixels) => pixels.at(across, down),
                };
                if let Some(tint) = layer.tint {
                    let [r, g, b, a] = tint.to_be_bytes();
                    let alpha = (u16::from(a) * u16::from(rgba[3]) + 127) / 255;
                    rgba = [r, g, b, alpha as u8];
                }
                blend(pixel, rgba);
            }
        }
        drop(whole);
        Ok(())
    }

    /// Paint one drawing whose box is `bounds`, inside `visible` only.
    pub(super) fn drawing(
        &mut self,
        visible: Rect,
        bounds: Rect,
        drawing: &Drawing,
        tint: Option<u32>,
    ) {
        if visible.width <= 0. || visible.height <= 0. {
            return;
        }
        let (columns, rows) = self.cover(visible);
        let window = Window {
            columns,
            rows: rows.start + self.top..rows.end + self.top,
        };
        let (width, top) = (self.view.width, self.top);
        let size = (bounds.width, bounds.height);
        drawing.paint((bounds.x, bounds.y), size, &window, tint, |x, y, rgba| {
            let at = ((y - top) * width + x) * 4;
            blend(&mut self.pixels[at..at + 4], rgba);
        });
    }
}

/// One transparent tile with the drawing in it, in straight alpha.
fn tiled(drawing: &Drawing, width: usize, height: usize) -> Vec<[u8; 4]> {
    let mut out = vec![[0; 4]; width * height];
    let window = Window {
        columns: 0..width,
        rows: 0..height,
    };
    let size = (width as f64, height as f64);
    drawing.paint((0., 0.), size, &window, None, |x, y, [r, g, b, a]| {
        let below = &mut out[y * width + x];
        let (top, under) = (u32::from(a), u32::from(below[3]));
        let rest = under * (255 - top) / 255;
        let alpha = top + rest;
        for (dst, src) in below.iter_mut().zip([r, g, b]) {
            let sum = u32::from(src) * top + u32::from(*dst) * rest;
            *dst = ((sum + alpha / 2) / alpha.max(1)) as u8;
        }
        below[3] = alpha as u8;
    });
    out
}
