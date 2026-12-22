use super::{
    FontError::*,
    Result, compound,
    sfnt::{bytes, long, signed, unsigned},
    simple,
};

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub on_curve: bool,
}

#[derive(Debug)]
pub struct Bounds {
    pub x_min: f64,
    pub y_min: f64,
    pub x_max: f64,
    pub y_max: f64,
}

#[derive(Default)]
pub struct Outline {
    pub(super) points: Vec<Point>,
    pub(super) ends: Vec<usize>,
}

impl Outline {
    pub fn contours(&self) -> impl Iterator<Item = &[Point]> {
        self.ends.iter().scan(0, |start, &end| {
            let contour = &self.points[*start..end];
            *start = end;
            Some(contour)
        })
    }

    /// Control bounds include off-curve points and may extend beyond the ink.
    pub fn bounds(&self) -> Option<Bounds> {
        let p = self.points.first()?;
        let mut b = Bounds {
            x_min: p.x,
            y_min: p.y,
            x_max: p.x,
            y_max: p.y,
        };
        for p in &self.points {
            b.x_min = b.x_min.min(p.x);
            b.y_min = b.y_min.min(p.y);
            b.x_max = b.x_max.max(p.x);
            b.y_max = b.y_max.max(p.y);
        }
        Some(b)
    }
}

pub(super) struct Budget {
    pub visits: usize,
    pub points: usize,
}

impl Default for Budget {
    fn default() -> Self {
        // Depth alone cannot stop a broad tree of repeated components.
        // Charge even empty glyphs and share both counters across a run.
        Self {
            visits: 16_384,
            points: 262_144,
        }
    }
}

pub(super) struct Outlines<'a> {
    glyf: &'a [u8],
    offsets: Vec<usize>,
}

impl<'a> Outlines<'a> {
    pub fn new(glyf: &'a [u8], loca: &[u8], format: i16, count: u16) -> Result<Self> {
        let mut offsets = Vec::with_capacity(count as usize + 1);
        for i in 0..=count as usize {
            let offset = match format {
                0 => unsigned(loca, 2 * i)? as usize * 2,
                1 => long(loca, 4 * i)? as usize,
                _ => return Err(Malformed),
            };
            if offset > glyf.len() || offsets.last().is_some_and(|&prev| offset < prev) {
                return Err(Malformed);
            }
            offsets.push(offset);
        }
        Ok(Self { glyf, offsets })
    }

    fn record(&self, id: u16) -> Result<&[u8]> {
        let i = id as usize;
        let end = *self.offsets.get(i + 1).ok_or(Malformed)?;
        Ok(&self.glyf[self.offsets[i]..end])
    }

    pub fn mark_center(&self, id: u16) -> Result<f64> {
        let data = self.record(id)?;
        if data.is_empty() {
            return Ok(0.);
        }
        // The header guides approximate positioning only. Allocation and
        // clipping still use the actual decoded points.
        Ok((f64::from(signed(data, 2)?) + f64::from(signed(data, 6)?)) * 0.5)
    }

    pub fn read(&self, id: u16, budget: &mut Budget) -> Result<Outline> {
        let mut outline = Outline::default();
        self.append(id, &mut outline, budget, &mut Vec::new())?;
        Ok(outline)
    }

    pub fn append(
        &self,
        id: u16,
        out: &mut Outline,
        budget: &mut Budget,
        path: &mut Vec<u16>,
    ) -> Result<()> {
        // Check the active path only. Siblings may share a valid component.
        // The depth ceiling also bounds repeated transformations per point.
        if path.contains(&id) {
            return Err(Malformed);
        }
        if path.len() >= 12 {
            return Err(Limit);
        }
        budget.visits = budget.visits.checked_sub(1).ok_or(Limit)?;
        let data = self.record(id)?;
        if data.is_empty() {
            return Ok(());
        }
        bytes(data, 0, 10)?;
        match signed(data, 0)? {
            -1 => {
                path.push(id);
                compound::decode(self, data, out, budget, path)?;
                path.pop();
                Ok(())
            }
            0 => Ok(()),
            n if n > 0 => simple::decode(data, n as usize, out, budget),
            _ => Err(Malformed),
        }
    }
}

pub(super) fn skip_instructions(data: &[u8], pos: usize) -> Result<usize> {
    // INVARIANT: Instructions are opaque bytes. Validate the span and
    // skip it without interpreting any TrueType bytecode.
    let length = unsigned(data, pos)? as usize;
    bytes(data, pos + 2, length)?;
    Ok(pos + 2 + length)
}
