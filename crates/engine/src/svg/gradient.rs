use super::{Matrix, Point};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Spread {
    Pad,
    Reflect,
    Repeat,
}

/// Colors along a line or outward from a point.
pub(super) struct Gradient {
    /// From the drawing's units to a space where the line runs from 0 to 1
    /// along x, or the circle has radius one around the origin.
    pub map: Matrix,
    pub radial: bool,
    pub spread: Spread,
    /// Positions in rising order with straight RGBA colors.
    pub stops: Vec<(f64, u32)>,
}

impl Gradient {
    pub fn color(&self, point: Point) -> u32 {
        let (x, y) = self.map.apply(point);
        let t = if self.radial { x.hypot(y) } else { x };
        let t = match self.spread {
            Spread::Pad => t.clamp(0., 1.),
            Spread::Repeat => t.rem_euclid(1.),
            Spread::Reflect => 1. - ((t.rem_euclid(2.)) - 1.).abs(),
        };
        let after = self.stops.partition_point(|(at, _)| *at <= t);
        let Some(&(high, b)) = self.stops.get(after) else {
            return self.stops.last().map_or(0, |stop| stop.1);
        };
        let Some(&(low, a)) = after.checked_sub(1).and_then(|i| self.stops.get(i)) else {
            return b;
        };
        let share = (t - low) / (high - low).max(1e-9);
        let (a, b) = (a.to_be_bytes(), b.to_be_bytes());
        let mix = |i: usize| {
            let (a, b) = (f64::from(a[i]), f64::from(b[i]));
            (a + (b - a) * share).round() as u8
        };
        u32::from_be_bytes([mix(0), mix(1), mix(2), mix(3)])
    }
}
