use super::{
    FontError::*,
    Result,
    outline::{Budget, Outline, Point, skip_instructions},
    sfnt::{signed, unsigned},
};

pub(super) fn decode(
    data: &[u8],
    count: usize,
    out: &mut Outline,
    budget: &mut Budget,
) -> Result<()> {
    let start = out.points.len();
    let points = unsigned(data, 10 + (count - 1) * 2)? as usize + 1;
    budget.points = budget.points.checked_sub(points).ok_or(Limit)?;
    // Require nonempty, ordered contours. This bounds the end array by
    // the charged point count even for malformed records.
    let mut previous = 0;
    for i in 0..count {
        let end = unsigned(data, 10 + i * 2)? as usize + 1;
        if end <= previous || end > points {
            return Err(Malformed);
        }
        out.ends.push(start + end);
        previous = end;
    }
    let mut pos = skip_instructions(data, 10 + count * 2)?;
    let mut flags = Vec::with_capacity(points);
    while flags.len() < points {
        let flag = byte(data, &mut pos)?;
        let extra = if flag & 8 != 0 {
            byte(data, &mut pos)? as usize
        } else {
            0
        };
        let end = flags.len() + extra + 1;
        if end > points {
            return Err(Malformed);
        }
        flags.resize(end, flag);
    }
    let mut x = 0i16;
    for &flag in &flags {
        x = x
            .checked_add(delta(data, &mut pos, flag)?)
            .ok_or(Malformed)?;
        out.points.push(Point {
            x: x.into(),
            y: 0.,
            on_curve: flag & 1 != 0,
        });
    }
    let mut y = 0i16;
    for (p, flag) in out.points[start..].iter_mut().zip(flags) {
        y = y
            .checked_add(delta(data, &mut pos, flag >> 1)?)
            .ok_or(Malformed)?;
        p.y = y.into();
    }
    Ok(())
}

fn byte(data: &[u8], pos: &mut usize) -> Result<u8> {
    let value = *data.get(*pos).ok_or(Malformed)?;
    *pos += 1;
    Ok(value)
}

// The same flag bit encodes the sign of a short delta or the absence
// of a long delta. The y flags are one bit above the x flags.
fn delta(data: &[u8], pos: &mut usize, flag: u8) -> Result<i16> {
    let positive_or_same = flag & 16 != 0;
    if flag & 2 != 0 {
        let n = i16::from(byte(data, pos)?);
        Ok(if positive_or_same { n } else { -n })
    } else if positive_or_same {
        Ok(0)
    } else {
        let n = signed(data, *pos)?;
        *pos += 2;
        Ok(n)
    }
}
