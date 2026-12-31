//! What a finished gradient can say about itself.
use super::*;

impl Ramp {
    /// The same gradient as a plain fade between two opposite sides.
    pub fn simple(&self) -> Option<Linear> {
        let [(first, a), (last, b)] = self.stops[..] else {
            return None;
        };
        let at = |place: Option<Offset>, share: f64| {
            place.is_none_or(|p| p.resolve(100.) == share && p.resolve(0.) == 0.)
        };
        let Shape::Angle(angle) = self.shape else {
            return None;
        };
        if self.repeats || !at(a, 0.) || !at(b, 100.) {
            return None;
        }
        let (horizontal, reverse) = match angle.rem_euclid(360.) {
            0. => (false, true),
            90. => (true, false),
            180. => (false, false),
            270. => (true, true),
            _ => return None,
        };
        let (start, end) = if reverse {
            (last, first)
        } else {
            (first, last)
        };
        Some(Linear {
            start,
            end,
            horizontal,
        })
    }

    /// One color for uses that cannot fade, such as text.
    pub fn average(&self) -> u32 {
        let shown: Vec<_> = self.stops.iter().filter(|s| s.0 & 255 != 0).collect();
        let count = shown.len().max(1) as u32;
        let channel = |shift: u32| {
            let sum: u32 = shown.iter().map(|s| s.0 >> shift & 255).sum();
            (sum / count) << shift
        };
        channel(24) | channel(16) | channel(8) | channel(0)
    }
}
