//! Exact pixel coverage of outlines. Each edge adds its signed area to the
//! cells it crosses, and one running sum along a row gives the coverage.
use super::{Clip, Contours, Drawing, Ink, Matrix, Point};
use std::ops::Range;

/// The pixels to produce, in the target's own columns and rows.
pub(crate) struct Window {
    pub columns: Range<usize>,
    pub rows: Range<usize>,
}

struct Cover {
    cells: Vec<f32>,
    width: usize,
    height: usize,
}

impl Cover {
    fn new(width: usize, height: usize) -> Self {
        // Two spare cells per row take what an edge pushes past the end.
        Self {
            cells: vec![0.; (width + 2) * height],
            width,
            height,
        }
    }

    /// Cut the edge where it leaves the window sideways. Everything to the
    /// left still counts, as an upright edge on the border.
    fn edge(&mut self, a: Point, b: Point) {
        let right = self.width as f64;
        if a.0 >= 0. && a.0 <= right && b.0 >= 0. && b.0 <= right {
            return self.line(a, b);
        }
        let mut cuts = [0., 1., 1.];
        let mut count = 1;
        for border in [0., right] {
            if (a.0 < border) != (b.0 < border) {
                cuts[count] = (border - a.0) / (b.0 - a.0);
                count += 1;
            }
        }
        if count == 3 && cuts[1] > cuts[2] {
            cuts.swap(1, 2);
        }
        let at = |t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let mut from = a;
        let ends = cuts[1..count].iter().map(|t| at(*t));
        for to in ends.chain([b]) {
            let clamp = |(x, y): Point| (x.clamp(0., right), y);
            self.line(clamp(from), clamp(to));
            from = to;
        }
    }

    fn line(&mut self, a: Point, b: Point) {
        if a.1 == b.1 {
            return;
        }
        let (sign, a, b) = if a.1 < b.1 { (1., a, b) } else { (-1., b, a) };
        if b.1 <= 0. || a.1 >= self.height as f64 {
            return;
        }
        let slope = (b.0 - a.0) / (b.1 - a.1);
        let mut x = if a.1 < 0. { a.0 - a.1 * slope } else { a.0 };
        let first = a.1.max(0.) as usize;
        let last = (b.1.ceil() as usize).min(self.height);
        for y in first..last {
            let row = &mut self.cells[y * (self.width + 2)..][..self.width + 2];
            let dy = b.1.min(y as f64 + 1.) - a.1.max(y as f64);
            let next = x + slope * dy;
            let d = dy * sign;
            let (x0, x1) = if x < next { (x, next) } else { (next, x) };
            let start = x0.floor();
            let (i, end) = (start as usize, x1.ceil() as usize);
            if end <= i + 1 {
                // The edge stays within one column on this row.
                let middle = (x + next) / 2. - start;
                row[i] += (d - d * middle) as f32;
                row[i + 1] += (d * middle) as f32;
            } else {
                let s = 1. / (x1 - x0);
                let left = 1. - (x0 - start);
                let a0 = 0.5 * s * left * left;
                let over = x1 - (end as f64 - 1.);
                let am = 0.5 * s * over * over;
                row[i] += (d * a0) as f32;
                if end == i + 2 {
                    row[i + 1] += (d * (1. - a0 - am)) as f32;
                } else {
                    let a1 = s * (1.5 - (x0 - start));
                    row[i + 1] += (d * (a1 - a0)) as f32;
                    for cell in &mut row[i + 2..end - 1] {
                        *cell += (d * s) as f32;
                    }
                    let a2 = a1 + (end - i - 3) as f64 * s;
                    row[end - 1] += (d * (1. - a2 - am)) as f32;
                }
                row[end] += (d * am) as f32;
            }
            x = next;
        }
    }

    fn outlines(contours: &Contours, map: Matrix, width: usize, height: usize) -> Self {
        let mut cover = Self::new(width, height);
        for contour in contours {
            let mut points = contour.iter().map(|p| map.apply(*p));
            let Some(first) = points.next() else { continue };
            let mut last = first;
            for point in points {
                cover.edge(last, point);
                last = point;
            }
            // Filling always closes the outline.
            cover.edge(last, first);
        }
        cover
    }

    /// Turn the sums of one row into coverage from zero to one.
    fn settle(&mut self, y: usize, even_odd: bool) -> &mut [f32] {
        let start = y * (self.width + 2);
        let row = &mut self.cells[start..start + self.width];
        let mut sum = 0.;
        for cell in row.iter_mut() {
            sum += *cell;
            *cell = if even_odd {
                let part = sum.abs() % 2.;
                if part > 1. { 2. - part } else { part }
            } else {
                sum.abs().min(1.)
            };
        }
        row
    }
}

fn covered(clip: &Clip, map: Matrix, (width, height): (usize, usize)) -> Cover {
    let mut cover = Cover::outlines(&clip.contours, map, width, height);
    for y in 0..height {
        cover.settle(y, clip.even_odd);
    }
    if let Some(outer) = &clip.outer {
        let outer = covered(outer, map, (width, height));
        for (cell, other) in cover.cells.iter_mut().zip(&outer.cells) {
            *cell *= other;
        }
    }
    cover
}

impl Drawing {
    /// Paint the part inside `window` of a drawing whose box starts at
    /// `origin` with this size. `tint` replaces every color but keeps how
    /// opaque each one is. The callback blends one straight color.
    pub(crate) fn paint(
        &self,
        origin: Point,
        size: Point,
        window: &Window,
        tint: Option<u32>,
        mut blend: impl FnMut(usize, usize, [u8; 4]),
    ) {
        let place = Matrix::translate(
            origin.0 - window.columns.start as f64,
            origin.1 - window.rows.start as f64,
        )
        .then_inner(self.place(size.0, size.1));
        let whole = (window.columns.len(), window.rows.len());
        let Some(back) = place.inverse() else { return };
        for shape in &self.shapes {
            // Work only on the rows and columns that the outline touches.
            let mut low = (f64::MAX, f64::MAX);
            let mut high = (f64::MIN, f64::MIN);
            for p in shape.contours.iter().flatten() {
                let (x, y) = place.apply(*p);
                low = (low.0.min(x), low.1.min(y));
                high = (high.0.max(x), high.1.max(y));
            }
            let from = |v: f64, limit: usize| v.floor().clamp(0., limit as f64) as usize;
            let to = |v: f64, limit: usize| v.ceil().clamp(0., limit as f64) as usize;
            let (left, top) = (from(low.0, whole.0), from(low.1, whole.1));
            let (right, bottom) = (to(high.0, whole.0), to(high.1, whole.1));
            if left >= right || top >= bottom {
                continue;
            }
            let part = (right - left, bottom - top);
            let map = Matrix::translate(-(left as f64), -(top as f64)).then_inner(place);
            let mut cover = Cover::outlines(&shape.contours, map, part.0, part.1);
            let clip = shape.clip.as_ref().map(|clip| covered(clip, map, part));
            for y in 0..part.1 {
                let row = cover.settle(y, shape.even_odd);
                if let Some(clip) = &clip {
                    let cut = &clip.cells[y * (part.0 + 2)..];
                    for (cell, other) in row.iter_mut().zip(cut) {
                        *cell *= other;
                    }
                }
                for (x, &amount) in row.iter().enumerate() {
                    if amount < 1. / 512. {
                        continue;
                    }
                    let (column, line) = (left + x, top + y);
                    let (color, fade) = match &shape.ink {
                        Ink::Solid(color) => (*color, 255),
                        Ink::Gradient(gradient, alpha) => {
                            let center = (column as f64 + 0.5, line as f64 + 0.5);
                            (gradient.color(back.apply(center)), *alpha)
                        }
                    };
                    let [r, g, b, a] = color.to_be_bytes();
                    let mut alpha = f32::from(a) * f32::from(fade) / 255. * amount;
                    let [r, g, b] = match tint {
                        Some(tint) => {
                            let [r, g, b, own] = tint.to_be_bytes();
                            alpha *= f32::from(own) / 255.;
                            [r, g, b]
                        }
                        None => [r, g, b],
                    };
                    let alpha = (alpha + 0.5) as u8;
                    if alpha != 0 {
                        let place = (window.columns.start + column, window.rows.start + line);
                        blend(place.0, place.1, [r, g, b, alpha]);
                    }
                }
            }
        }
    }
}
