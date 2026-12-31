//! A gradient at one size, ready to answer for each pixel.
use super::{Extent, Ramp, Shape};
use crate::css::object::Offset;

/// Entries between the first and last stop. A channel has 256 levels, so
/// more would rarely change a pixel.
const TABLE: usize = 512;

enum Map {
    /// The share along the line is `x * a + y * b + c`.
    Line(f64, f64, f64),
    /// Center and the inverse of both radii.
    Round(f64, f64, f64, f64),
    Turn(f64, f64, f64),
}

pub(crate) struct Shade {
    map: Map,
    /// The first stop and the distance to the last one.
    start: f64,
    span: f64,
    repeats: bool,
    table: Vec<[u8; 4]>,
    after: [u8; 4],
}

impl Ramp {
    /// Fit the gradient to a box. `zoom` is device pixels per CSS pixel.
    pub fn shade(&self, (w, h): (f64, f64), zoom: f64) -> Shade {
        let at = |o: Offset, whole: f64| o.scaled(whole, zoom);
        let (cx, cy) = (at(self.center[0], w), at(self.center[1], h));
        let (map, length) = match self.shape {
            Shape::Angle(_) | Shape::Corner(..) => {
                let (dx, dy) = match self.shape {
                    Shape::Angle(angle) => {
                        let (sin, cos) = angle.to_radians().sin_cos();
                        (sin, -cos)
                    }
                    // The fade runs across the diagonal, not along it.
                    Shape::Corner(right, bottom) => {
                        let size = w.hypot(h).max(1e-9);
                        let sign = |far: bool| if far { 1. } else { -1. };
                        (h / size * sign(right), w / size * sign(bottom))
                    }
                    _ => unreachable!("only lines reach this arm"),
                };
                let length = (w * dx).abs() + (h * dy).abs();
                let unit = 1. / length.max(1e-9);
                let c = 0.5 - (w / 2. * dx + h / 2. * dy) * unit;
                (Map::Line(dx * unit, dy * unit, c), length)
            }
            Shape::Radial {
                circle,
                extent,
                size,
            } => {
                let (rx, ry) = match size {
                    Some([x, y]) => (at(x, w), at(y, h)),
                    None => reach(circle, extent, (cx, cy), (w, h)),
                };
                let (rx, ry) = (rx.max(1e-6), ry.max(1e-6));
                (Map::Round(cx, cy, 1. / rx, 1. / ry), rx)
            }
            Shape::Conic(from) => (Map::Turn(cx, cy, from / 360.), 1.),
        };
        self.fade(map, length, zoom)
    }

    /// Place every stop and mix the colors between them once.
    fn fade(&self, map: Map, length: f64, zoom: f64) -> Shade {
        let count = self.stops.len();
        let mut places: Vec<Option<f64>> = self
            .stops
            .iter()
            .map(|(_, at)| at.map(|o| o.scaled(length, zoom) / length.max(1e-9)))
            .collect();
        places[0].get_or_insert(0.);
        places[count - 1].get_or_insert(1.);
        // A stop never lies before an earlier one.
        let mut last = f64::MIN;
        for place in places.iter_mut().flatten() {
            last = place.max(last);
            *place = last;
        }
        // Stops without a place share the gap between their neighbors.
        let mut stops: Vec<f64> = Vec::with_capacity(count);
        for i in 0..count {
            stops.push(places[i].unwrap_or_else(|| {
                let next = (i + 1..count).find(|&j| places[j].is_some());
                let next = next.expect("the last stop has a place");
                let before = stops[i - 1];
                let gap = places[next].expect("just found") - before;
                before + gap / (next - i + 1) as f64
            }));
        }
        let start = stops[0];
        let span = stops[count - 1] - start;
        let color = |i: usize| self.stops[i].0.to_be_bytes();
        let mut next = 1;
        let table = (0..TABLE)
            .map(|n| {
                let t = start + span * (n as f64 + 0.5) / TABLE as f64;
                while next + 1 < count && stops[next] <= t {
                    next += 1;
                }
                let gap = stops[next] - stops[next - 1];
                let share = (t - stops[next - 1]) / gap.max(1e-12);
                mix(color(next - 1), color(next), share.clamp(0., 1.))
            })
            .collect();
        Shade {
            map,
            start,
            span,
            repeats: self.repeats && span > 1e-9,
            table,
            after: color(count - 1),
        }
    }
}

fn reach(circle: bool, extent: Extent, (cx, cy): (f64, f64), (w, h): (f64, f64)) -> (f64, f64) {
    let near = matches!(extent, Extent::ClosestSide | Extent::ClosestCorner);
    let side = |at: f64, size: f64| {
        let (a, b) = (at.abs(), (size - at).abs());
        if near { a.min(b) } else { a.max(b) }
    };
    let (x, y) = (side(cx, w), side(cy, h));
    let corner = matches!(extent, Extent::ClosestCorner | Extent::FarthestCorner);
    match (circle, corner) {
        (true, true) => (x.hypot(y), x.hypot(y)),
        (true, false) if near => (x.min(y), x.min(y)),
        (true, false) => (x.max(y), x.max(y)),
        // The ellipse through a corner has the shape of the one at the sides.
        (false, true) => (x * std::f64::consts::SQRT_2, y * std::f64::consts::SQRT_2),
        (false, false) => (x, y),
    }
}

/// Weigh both colors by opacity, or a transparent one would tint the other.
fn mix(a: [u8; 4], b: [u8; 4], share: f64) -> [u8; 4] {
    let left = f64::from(a[3]) * (1. - share);
    let right = f64::from(b[3]) * share;
    let alpha = left + right;
    if alpha <= 0. {
        return [0; 4];
    }
    let channel =
        |i: usize| ((f64::from(a[i]) * left + f64::from(b[i]) * right) / alpha).round() as u8;
    [channel(0), channel(1), channel(2), alpha.round() as u8]
}

impl Shade {
    /// The color at a point measured from the corner of the box.
    pub fn color(&self, x: f64, y: f64) -> [u8; 4] {
        let t = match self.map {
            Map::Line(a, b, c) => x * a + y * b + c,
            Map::Round(cx, cy, rx, ry) => ((x - cx) * rx).hypot((y - cy) * ry),
            Map::Turn(cx, cy, from) => {
                let turn = (x - cx).atan2(cy - y) / std::f64::consts::TAU;
                (turn - from).rem_euclid(1.)
            }
        };
        let mut t = t - self.start;
        if self.repeats {
            t = t.rem_euclid(self.span);
        } else if t >= self.span {
            return self.after;
        }
        let place = t / self.span.max(1e-12) * TABLE as f64;
        self.table[(place.max(0.) as usize).min(TABLE - 1)]
    }
}

#[cfg(test)]
mod tests {
    use crate::css::{gradient::Source, token::tokenize};

    fn colors(css: &str, size: (f64, f64), points: &[(f64, f64)]) -> Vec<[u8; 4]> {
        let source = Source::parse(&tokenize(css)[0]).expect(css);
        let shade = source.resolve(0xff, 16., 16.).shade(size, 1.);
        points.iter().map(|&(x, y)| shade.color(x, y)).collect()
    }

    #[test]
    fn stops_fall_where_the_css_grammar_puts_them() {
        let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
        let hard = "linear-gradient(90deg, red 0 50%, blue 50% 100%)";
        assert_eq!(
            colors(
                hard,
                (100., 10.),
                &[(1., 5.), (49., 5.), (51., 5.), (99., 5.)]
            ),
            [red, red, blue, blue]
        );
        let stripes = "repeating-linear-gradient(to right, red 0 10px, blue 10px 20px)";
        assert_eq!(
            colors(
                stripes,
                (100., 10.),
                &[(5., 0.), (15., 0.), (25., 0.), (95., 0.)]
            ),
            [red, blue, red, blue]
        );
        let round = "radial-gradient(circle closest-side at 50% 50%, red 50%, blue 50%)";
        assert_eq!(
            colors(
                round,
                (100., 100.),
                &[(50., 50.), (70., 50.), (80., 50.), (0., 0.)]
            ),
            [red, red, blue, blue]
        );
        let pie = "conic-gradient(red 90deg, blue 0)";
        assert_eq!(
            colors(pie, (10., 10.), &[(9., 1.), (9., 9.), (1., 9.), (1., 1.)]),
            [red, blue, blue, blue]
        );
        // The middle of a corner gradient touches the two other corners.
        let corner = "linear-gradient(to bottom right, black, black 49%, white 51%)";
        let ends = colors(corner, (200., 10.), &[(0., 0.), (90., 5.), (110., 5.)]);
        assert_eq!(ends, [[0, 0, 0, 255], [0, 0, 0, 255], [255; 4]]);
        let split = colors("linear-gradient(red, lime, blue)", (1., 100.), &[(0., 50.)]);
        assert!(split[0][1] > 250, "{split:?}");
    }

    #[test]
    fn a_plain_fade_is_recognized_and_a_bent_one_is_not() {
        let simple = |css: &str| {
            let source = Source::parse(&tokenize(css)[0])?;
            source.resolve(0, 16., 16.).simple()
        };
        for css in [
            "linear-gradient(red, blue)",
            "linear-gradient(to left in oklch, blue 0%, red 100%)",
            "linear-gradient(.25turn, red, blue)",
        ] {
            assert!(simple(css).is_some(), "{css}");
        }
        for css in [
            "linear-gradient(red 1px, blue)",
            "linear-gradient(red, lime, blue)",
            "linear-gradient(45deg, red, blue)",
            "repeating-linear-gradient(red, blue)",
            "linear-gradient(red)",
            "linear-gradient(to left left, red, blue)",
            "linear-gradient(red, nothing)",
        ] {
            assert!(simple(css).is_none(), "{css}");
        }
    }
}
