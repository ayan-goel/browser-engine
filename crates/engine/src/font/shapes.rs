//! Reuse of decoded glyphs at one size. Body text repeats a few dozen shapes
//! thousands of times, and decoding and flattening each outline again cost
//! far more than placing its ink.
use super::{
    Bounds, Font,
    FontError::*,
    Result,
    curve::{self, Pixel},
    outline::Budget,
    scan::{Scanner, Span},
};
use std::collections::HashMap;
use std::sync::Arc;

/// Limit live cache storage independently of run masks. At 24 bytes per
/// span the cache holds at most 3 MiB of span payload plus key metadata.
const MAX_SPANS: usize = 128 * 1024;
const MAX_SHAPES: usize = 4096;

/// Limits that every run spends, whether or not a shape was cached.
#[derive(Default)]
pub(super) struct Work {
    budget: Budget,
    pub scan: Scanner,
}

impl Work {
    fn left(&self) -> [usize; 4] {
        [
            self.budget.visits,
            self.budget.points,
            self.scan.edges,
            self.scan.crossings,
        ]
    }

    fn charge(&mut self, cost: [usize; 4]) -> Result<()> {
        let take = |left: &mut usize, cost| {
            *left = left.checked_sub(cost).ok_or(Limit)?;
            Ok(())
        };
        take(&mut self.budget.visits, cost[0])?;
        take(&mut self.budget.points, cost[1])?;
        take(&mut self.scan.edges, cost[2])?;
        take(&mut self.scan.crossings, cost[3])
    }
}

pub(super) struct Shape {
    pub bounds: Option<Bounds>,
    /// Whole pixels from the baseline to the first row, negative upward.
    pub top: i32,
    pub spans: Box<[Span]>,
    cost: [usize; 4],
}

#[derive(Default)]
pub(crate) struct Shapes {
    // The size is compared by its bits. Only finite positive sizes scale.
    entries: HashMap<(usize, u64, u16), Arc<Shape>>,
    spans: usize,
}

impl Shapes {
    pub(super) fn get(
        &mut self,
        font: &Font<'_>,
        face: usize,
        px: f64,
        id: u16,
        scale: f64,
        work: &mut Work,
    ) -> Result<Arc<Shape>> {
        let key = (face, px.to_bits(), id);
        if let Some(shape) = self.entries.get(&key) {
            // INVARIANT: A hit spends what a decode would. Otherwise the
            // same run could pass or fail depending on earlier pages.
            work.charge(shape.cost)?;
            return Ok(shape.clone());
        }
        let shape = Arc::new(Shape::new(font, id, scale, 0, work)?);
        // Start over when full. Eviction order would cost more to track
        // than the few shapes the next lines decode again.
        if self.entries.len() == MAX_SHAPES || self.spans + shape.spans.len() > MAX_SPANS {
            self.entries.clear();
            self.spans = 0;
        }
        self.spans += shape.spans.len();
        self.entries.insert(key, shape.clone());
        Ok(shape)
    }
}

impl Shape {
    pub(super) fn new(
        font: &Font<'_>,
        id: u16,
        scale: f64,
        y_offset: i32,
        work: &mut Work,
    ) -> Result<Self> {
        let before = work.left();
        let mut outline = font.outlines.read(id, &mut work.budget)?;
        // Moving finished spans would round a mark to whole sample rows.
        // Translate before measuring and flattening. Only the uncached
        // path may supply an offset because the cache key omits it.
        if y_offset != 0 {
            for point in &mut outline.points {
                point.y += f64::from(y_offset);
            }
        }
        let bounds = outline.bounds();
        let top = bounds
            .as_ref()
            .map_or(0, |b| (-b.y_max * scale).floor() as i32);
        let origin = Pixel {
            x: 0.,
            y: -f64::from(top),
        };
        for contour in outline.contours() {
            curve::flatten(contour, origin, scale, &mut |a, b| work.scan.line(a, b))?;
        }
        let spans = work.scan.spans()?.into_boxed_slice();
        let after = work.left();
        Ok(Self {
            bounds,
            top,
            spans,
            cost: std::array::from_fn(|i| before[i] - after[i]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_shapes_keep_pixels_and_spend_the_same_limits() {
        let font = Font::bundled().unwrap();
        let mut shapes = Shapes::default();
        let text = "Water & wave, 1234 \u{e9}\u{2014}";
        for px in [16., 13.7, 16., 41.3] {
            let fresh = font.rasterize(text, px).unwrap();
            for _ in 0..2 {
                let again = font.rasterize_cached(0, &mut shapes, text, px, || false);
                assert_eq!(again.unwrap(), fresh);
            }
        }
        let id = font.glyph('g').unwrap();
        let (mut first, mut second) = (Work::default(), Work::default());
        let mut shapes = Shapes::default();
        for work in [&mut first, &mut second] {
            shapes.get(&font, 0, 16., id, 16. / 2048., work).unwrap();
        }
        assert_eq!(first.left(), second.left());
        second.scan.crossings = 1;
        let refused = shapes.get(&font, 0, 16., id, 16. / 2048., &mut second);
        assert!(matches!(refused, Err(Limit)));
    }
}

#[cfg(test)]
#[test]
fn a_full_cache_restarts_without_retaining_the_old_span_charge() {
    let font = Font::bundled().unwrap();
    let id = font.glyph('A').unwrap();
    let mut shapes = Shapes::default();
    let mut work = Work::default();
    let shape = shapes
        .get(&font, 0, 16., id, 16. / 2048., &mut work)
        .unwrap();
    let count = shape.spans.len();
    assert!(count > 0);
    // Seed the exact boundary without manufacturing a large font. A hit
    // consumes run work but must not double-charge cache occupancy.
    shapes.spans = MAX_SPANS;
    shapes
        .get(&font, 0, 16., id, 16. / 2048., &mut work)
        .unwrap();
    assert_eq!(shapes.spans, MAX_SPANS);
    shapes
        .get(&font, 1, 16., id, 16. / 2048., &mut work)
        .unwrap();
    assert_eq!(shapes.spans, count);
    assert_eq!(shapes.entries.len(), 1);
}
