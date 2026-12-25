//! Blurred box shadows in closed form.
//!
//! CSS asks for a Gaussian whose deviation is half the blur length. Three
//! box filters, each as wide as the blur, have that exact variance and a
//! cubic running sum. A shadow is a stack of horizontal strips, so each
//! pixel is a short weighted sum. No mask is stored, and a pixel depends
//! only on its document position, so adjacent windows join exactly.
use super::{Frame, PaintError, Rect, blend};
use crate::layout::{Curve, Shadow, Silhouette, interval};
use std::ops::Range;

/// Work units for one frame at a scale of one. A unit is one blended pixel
/// or one strip evaluated at a pixel. The interpreted guest spends about 140
/// fuel on each, so this ceiling refuses a frame before the guest's own
/// cutoff would stop it without a reason.
const BUDGET: f64 = 2_621_440.;
/// Larger scales cover more pixels with the same page, up to this factor.
const MAX_FACTOR: f64 = 16.;
/// Strips per filter width. A finer cut of a corner changes no channel by
/// more than one step once it is blurred.
const DETAIL: f64 = 16.;

/// Work left for shadows in one frame.
pub(super) struct Budget(u64);

impl Budget {
    pub fn new(scale: f64) -> Self {
        Self((BUDGET * (scale * scale).clamp(1., MAX_FACTOR)) as u64)
    }

    fn charge(&mut self, units: u64) -> Result<(), PaintError> {
        self.0 = self.0.checked_sub(units).ok_or(PaintError::Limit)?;
        Ok(())
    }
}

/// Share of the three filters that lies left of `t` filter widths.
fn sum(t: f64) -> f64 {
    let tail = |d: f64| d * d * d / 6.;
    if t <= -1.5 {
        0.
    } else if t < -0.5 {
        tail(t + 1.5)
    } else if t <= 0.5 {
        0.5 + t * (0.75 - t * t / 3.)
    } else if t < 1.5 {
        1. - tail(1.5 - t)
    } else {
        1.
    }
}

/// Part of one row's coverage that a strip supplies, and its side inset.
struct Strip {
    weight: f64,
    inset: f64,
}

struct Shape {
    outline: Silhouette,
    step: f64,
}

impl Shape {
    fn new(outline: Silhouette) -> Self {
        let step = (outline.blur / DETAIL).ceil().max(1.);
        Self { outline, step }
    }

    /// Corner strips within reach of a row, as offsets from the outer edge.
    fn corner(&self, distance: f64) -> Range<usize> {
        let height = self.outline.axes[1];
        let last = (height / self.step).ceil();
        let index = |v: f64| (v / self.step).clamp(0., last);
        let reach = self.outline.reach();
        index((distance - reach).floor()) as usize..index((distance + reach).ceil()).ceil() as usize
    }

    /// Distances of a row center from the top and bottom edges.
    fn distances(&self, y: f64) -> [f64; 2] {
        let rect = self.outline.rect;
        [y - rect.y, rect.y + rect.height - y]
    }

    fn count(&self, y: f64) -> usize {
        let [top, bottom] = self.distances(y);
        1 + self.corner(top).len() + self.corner(bottom).len()
    }

    fn strips(&self, y: f64, strips: &mut Vec<Strip>) {
        strips.clear();
        let Silhouette { rect, axes, blur } = self.outline;
        let part = |from: f64, to: f64, at: f64| sum((to - at) / blur) - sum((from - at) / blur);
        let [top, bottom] = self.distances(y);
        strips.push(Strip {
            weight: part(axes[1], rect.height - axes[1], top),
            inset: 0.,
        });
        for distance in [top, bottom] {
            for index in self.corner(distance) {
                let from = index as f64 * self.step;
                let to = (from + self.step).min(axes[1]);
                let row = interval(rect, axes, rect.y + (from + to) / 2.);
                strips.push(Strip {
                    weight: part(from, to, distance),
                    inset: row.start - rect.x,
                });
            }
        }
        strips.retain(|strip| strip.weight > 0.);
    }
}

fn pixels(span: Range<f64>, within: &Range<usize>) -> Range<usize> {
    let edge = |v: f64| ((v - 0.5).ceil() as usize).clamp(within.start, within.end);
    let start = edge(span.start);
    start..edge(span.end).max(start)
}

impl Frame {
    /// Paint outside the border box only. A translucent box must not show
    /// its own shadow through itself.
    pub fn shadow(
        &mut self,
        clip: Rect,
        bounds: Rect,
        (curve, shadow): (Curve, Shadow),
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<(), PaintError> {
        let shape = Shape::new(shadow.cast(curve, bounds, self.view.scale));
        let rect = shape.outline.rect;
        if rect.width <= 0. || rect.height <= 0. {
            return Ok(());
        }
        let reach = shape.outline.reach();
        let visible = clip.intersect(rect.inflate(reach, reach));
        if visible.width <= 0. || visible.height <= 0. {
            return Ok(());
        }
        let (columns, rows) = self.cover(visible);
        let axes = curve.axes(bounds);
        let top = self.top;
        let center = |y: usize| (y + top) as f64 + 0.5;
        let hole = |y: usize| pixels(interval(bounds, axes, center(y)), &columns);
        // INVARIANT: Charge the whole visible shadow before its first pixel.
        // Large blurs and radii only cost what this window shows of them.
        let mut units = 0;
        for y in rows.clone() {
            let outside = columns.len() - hole(y).len();
            let ramp = (4. * reach + 2. * shape.outline.axes[0]).ceil() as usize;
            let strips = if reach > 0. {
                shape.count(center(y))
            } else {
                0
            };
            units += 1 + outside as u64 + outside.min(ramp) as u64 * strips as u64;
        }
        self.shadows.charge(units)?;
        let mut strips = Vec::new();
        for y in rows {
            if cancelled() {
                return Err(PaintError::Cancelled);
            }
            let hole = hole(y);
            let sides = [columns.start..hole.start, hole.end..columns.end];
            if reach == 0. {
                let span = pixels(interval(rect, shape.outline.axes, center(y)), &columns);
                for side in sides {
                    let x = side.start.max(span.start)..side.end.min(span.end);
                    if x.start < x.end {
                        self.tint(y, x, shadow.color, |_| 1.);
                    }
                }
                continue;
            }
            shape.strips(center(y), &mut strips);
            let total: f64 = strips.iter().map(|s| s.weight).sum();
            let inset = strips.iter().map(|s| s.inset).fold(0., f64::max);
            // Past this distance from both sides every strip is saturated.
            let inner = rect.x + inset + reach..rect.x + rect.width - inset - reach;
            let blur = shape.outline.blur;
            for side in sides {
                self.tint(y, side, shadow.color, |x| {
                    if inner.contains(&x) {
                        return total;
                    }
                    let (left, right) = (x - rect.x, rect.x + rect.width - x);
                    let covered = |s: &Strip| {
                        let sides = sum((left - s.inset) / blur) + sum((right - s.inset) / blur);
                        s.weight * (sides - 1.)
                    };
                    strips.iter().map(covered).sum()
                });
            }
        }
        Ok(())
    }

    fn tint(&mut self, y: usize, x: Range<usize>, color: u32, cover: impl Fn(f64) -> f64) {
        let [r, g, b, a] = color.to_be_bytes();
        let start = x.start;
        for (n, pixel) in self
            .row(y, &x)
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
        {
            let share = cover((start + n) as f64 + 0.5).clamp(0., 1.);
            blend(pixel, [r, g, b, (f64::from(a) * share + 0.5) as u8]);
        }
    }
}
