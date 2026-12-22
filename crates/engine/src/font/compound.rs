use super::{
    FontError::*,
    Result,
    outline::{Budget, Outline, Outlines, Point, skip_instructions},
    sfnt::{bytes, signed, unsigned},
};

const WORDS: u16 = 1;
const XY: u16 = 2;
const ROUND: u16 = 4;
const MORE: u16 = 32;
const INSTRUCTIONS: u16 = 256;
const SCALED: u16 = 0x800;
const UNSCALED: u16 = 0x1000;

pub(super) fn decode(
    font: &Outlines<'_>,
    data: &[u8],
    out: &mut Outline,
    budget: &mut Budget,
    path: &mut Vec<u16>,
) -> Result<()> {
    let parent = out.points.len();
    let mut pos = 10;
    let mut instructions = false;
    loop {
        let flags = unsigned(data, pos)?;
        let id = unsigned(data, pos + 2)?;
        pos += 4;
        let args = arguments(data, &mut pos, flags)?;
        let matrix = Matrix::read(data, &mut pos, flags)?;
        let start = out.points.len();
        font.append(id, out, budget, path)?;
        let (before, child) = out.points.split_at_mut(start);
        for p in child.iter_mut() {
            (p.x, p.y) = matrix.apply(p.x, p.y);
        }
        let (dx, dy) = matrix.offset(flags, args, &before[parent..], child)?;
        for p in child {
            p.x += dx;
            p.y += dy;
            // Refuse explosive transforms before they reach the pixel grid.
            if p.x.abs() > 65_536. || p.y.abs() > 65_536. {
                return Err(Limit);
            }
        }
        instructions |= flags & INSTRUCTIONS != 0;
        if flags & MORE == 0 {
            break;
        }
    }
    if instructions {
        skip_instructions(data, pos)?;
    }
    Ok(())
}

fn arguments(data: &[u8], pos: &mut usize, flags: u16) -> Result<(u16, u16)> {
    if flags & WORDS != 0 {
        let args = (unsigned(data, *pos)?, unsigned(data, *pos + 2)?);
        *pos += 4;
        return Ok(args);
    }
    let args = bytes(data, *pos, 2)?;
    *pos += 2;
    let extend = |v: u8| {
        if flags & XY != 0 {
            v as i8 as i16 as u16
        } else {
            v as u16
        }
    };
    Ok((extend(args[0]), extend(args[1])))
}

struct Matrix(f64, f64, f64, f64);

impl Matrix {
    fn read(data: &[u8], pos: &mut usize, flags: u16) -> Result<Self> {
        let mut factor = || -> Result<f64> {
            let n = signed(data, *pos)?;
            *pos += 2;
            Ok(f64::from(n) / 16384.)
        };
        match flags & (8 | 64 | 128) {
            0 => Ok(Self(1., 0., 0., 1.)),
            8 => {
                let scale = factor()?;
                Ok(Self(scale, 0., 0., scale))
            }
            64 => Ok(Self(factor()?, 0., 0., factor()?)),
            128 => Ok(Self(factor()?, factor()?, factor()?, factor()?)),
            _ => Err(Malformed),
        }
    }

    fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (self.0 * x + self.2 * y, self.1 * x + self.3 * y)
    }

    fn offset(
        &self,
        flags: u16,
        (a, b): (u16, u16),
        parent: &[Point],
        child: &[Point],
    ) -> Result<(f64, f64)> {
        if flags & XY == 0 {
            // Point numbers are local to this compound and the newly
            // transformed component, even when the compound is nested.
            let p = parent.get(a as usize).ok_or(Malformed)?;
            let q = child.get(b as usize).ok_or(Malformed)?;
            return Ok((p.x - q.x, p.y - q.y));
        }
        let mut offset = (f64::from(a as i16), f64::from(b as i16));
        if flags & SCALED != 0 {
            if flags & UNSCALED != 0 {
                return Err(Malformed);
            }
            offset = self.apply(offset.0, offset.1);
        }
        if flags & ROUND != 0 {
            offset = (offset.0.round(), offset.1.round());
        }
        Ok(offset)
    }
}
