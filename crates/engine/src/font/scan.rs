use super::{FontError::*, Result, curve::Pixel};

#[derive(PartialOrd, Ord, PartialEq, Eq)]
struct Crossing {
    row: usize,
    column: usize,
    direction: i8,
}

pub(super) struct Scanner {
    edges: usize,
    crossings: usize,
    writes: usize,
    events: Vec<Crossing>,
}

impl Default for Scanner {
    fn default() -> Self {
        // Bound work separately from mask size. A glyph can cross the same
        // pixel many times and many glyphs can overlap at the same origin.
        Self {
            edges: 262_144,
            crossings: 1_048_576,
            writes: 67_108_864,
            events: Vec::new(),
        }
    }
}

fn sample(value: f64) -> usize {
    // The first sample center at or after this boundary owns it.
    (value * 4. - 0.5).ceil() as usize
}

impl Scanner {
    pub fn line(&mut self, a: Pixel, b: Pixel) -> Result<()> {
        self.edges = self.edges.checked_sub(1).ok_or(Limit)?;
        let (a, b, direction) = if a.y < b.y { (a, b, 1) } else { (b, a, -1) };
        let rows = sample(a.y)..sample(b.y);
        self.crossings = self.crossings.checked_sub(rows.len()).ok_or(Limit)?;
        // Cap the largest uninterrupted sort and reuse scratch space between glyphs.
        if self.events.len() + rows.len() > 65_536 {
            return Err(Limit);
        }
        self.events.try_reserve(rows.len()).map_err(|_| Limit)?;
        // Half-open rows count shared vertices once and skip horizontal edges.
        for row in rows {
            let y = (row as f64 + 0.5) * 0.25;
            let x = a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y));
            self.events.push(Crossing {
                row,
                column: sample(x),
                direction,
            });
        }
        Ok(())
    }

    pub fn fill(&mut self, samples: &mut [u16], width: usize) -> Result<()> {
        self.events.sort_unstable();
        let mut winding = 0i32;
        let mut start = 0;
        let mut row = 0;
        for event in self.events.drain(..) {
            if winding == 0 {
                row = event.row;
                start = event.column;
            } else if event.row != row {
                return Err(Malformed);
            }
            winding += i32::from(event.direction);
            if winding != 0 {
                continue;
            }
            let end = event.column;
            self.writes = self.writes.checked_sub(end - start).ok_or(Limit)?;
            if end > width * 4 {
                return Err(Malformed);
            }
            let base = (row / 4) * width;
            let pixels = samples.get_mut(base..base + width).ok_or(Malformed)?;
            // Union samples across glyphs. A counter in one glyph must
            // never erase coverage already contributed by another.
            for x in start..end {
                pixels[x / 4] |= 1 << ((row % 4) * 4 + x % 4);
            }
        }
        if winding != 0 {
            return Err(Malformed);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertical(scan: &mut Scanner, x: f64, from: f64, to: f64) -> Result<()> {
        scan.line(Pixel { x, y: from }, Pixel { x, y: to })
    }

    #[test]
    fn respects_independent_edge_crossing_and_sample_limits() {
        let mut scan = Scanner {
            edges: 2,
            crossings: 8,
            writes: 16,
            events: Vec::new(),
        };
        vertical(&mut scan, 0., 0., 1.).unwrap();
        vertical(&mut scan, 1., 1., 0.).unwrap();
        let mut pixels = [0];
        scan.fill(&mut pixels, 1).unwrap();
        assert_eq!(pixels, [u16::MAX]);
        assert_eq!((scan.edges, scan.crossings, scan.writes), (0, 0, 0));
        assert_eq!(vertical(&mut scan, 0., 0., 0.), Err(Limit));
        scan.edges = 3;
        assert_eq!(vertical(&mut scan, 0., 0., 1.), Err(Limit));
        scan.crossings = 8;
        vertical(&mut scan, 0., 0., 1.).unwrap();
        vertical(&mut scan, 1., 1., 0.).unwrap();
        assert_eq!(scan.fill(&mut pixels, 1), Err(Limit));
    }

    #[test]
    fn caps_a_single_glyph_sort() {
        let mut scan = Scanner::default();
        vertical(&mut scan, 0., 0., 16383.75).unwrap();
        vertical(&mut scan, 1., 0., 0.25).unwrap();
        assert_eq!(vertical(&mut scan, 1., 0., 0.25), Err(Limit));
    }

    #[test]
    fn overlapping_contours_use_nonzero_winding_and_glyphs_union_coverage() {
        let mut scan = Scanner::default();
        let mut pixels = [0; 3];
        for x in [0., 1.] {
            vertical(&mut scan, x, 0., 1.).unwrap();
            vertical(&mut scan, x + 2., 1., 0.).unwrap();
        }
        scan.fill(&mut pixels, 3).unwrap();
        assert_eq!(pixels, [u16::MAX; 3]);
        vertical(&mut scan, 1., 1., 0.).unwrap();
        vertical(&mut scan, 2., 0., 1.).unwrap();
        scan.fill(&mut pixels, 3).unwrap();
        assert_eq!(pixels, [u16::MAX; 3]);
    }
}
