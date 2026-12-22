use super::{Point, Result};

#[derive(Clone, Copy)]
pub(super) struct Pixel {
    pub x: f64,
    pub y: f64,
}

impl Pixel {
    fn midpoint(self, other: Self) -> Self {
        Self {
            x: (self.x + other.x) * 0.5,
            y: (self.y + other.y) * 0.5,
        }
    }
}

type Line<'a> = dyn FnMut(Pixel, Pixel) -> Result<()> + 'a;

pub(super) fn flatten(
    points: &[Point],
    origin: Pixel,
    scale: f64,
    line: &mut Line<'_>,
) -> Result<()> {
    let map = |p: &Point| Pixel {
        x: origin.x + p.x * scale,
        y: origin.y - p.y * scale,
    };
    let first = &points[0];
    let last = &points[points.len() - 1];
    // A closed contour can begin between two off-curve points. Insert
    // their implied on-curve midpoint just as at any other adjacent pair.
    let (start, rest) = if first.on_curve {
        (map(first), &points[1..])
    } else if last.on_curve {
        (map(last), &points[..points.len() - 1])
    } else {
        (map(last).midpoint(map(first)), points)
    };
    let mut pen = start;
    let mut control: Option<Pixel> = None;
    for point in rest {
        let next = map(point);
        if let Some(handle) = control {
            let end = if point.on_curve {
                next
            } else {
                handle.midpoint(next)
            };
            quadratic(pen, handle, end, line)?;
            pen = end;
        } else if point.on_curve {
            line(pen, next)?;
            pen = next;
        }
        control = (!point.on_curve).then_some(next);
    }
    match control {
        Some(handle) => quadratic(pen, handle, start, line),
        None => line(pen, start),
    }
}

fn quadratic(a: Pixel, b: Pixel, c: Pixel, line: &mut Line<'_>) -> Result<()> {
    // The largest deviation from the chord occurs at t=1/2. Each split
    // quarters it, so bounded pixel coordinates also bound recursion.
    let left = a.midpoint(b);
    let right = b.midpoint(c);
    let mid = left.midpoint(right);
    let chord = a.midpoint(c);
    if (mid.x - chord.x).abs().max((mid.y - chord.y).abs()) <= 1. / 16. {
        return line(a, c);
    }
    quadratic(a, left, mid, line)?;
    quadratic(mid, right, c, line)
}
