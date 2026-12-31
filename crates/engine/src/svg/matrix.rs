use super::Point;
use super::path::numbers;

/// Columns a b, c d and e f, as in the SVG notation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Matrix(pub [f64; 6]);

impl Matrix {
    pub const ONE: Self = Self([1., 0., 0., 1., 0., 0.]);

    pub fn translate(x: f64, y: f64) -> Self {
        Self([1., 0., 0., 1., x, y])
    }

    pub fn scale(x: f64, y: f64) -> Self {
        Self([x, 0., 0., y, 0., 0.])
    }

    /// Apply `inner` first and this one to its result.
    pub fn then_inner(self, inner: Self) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let [g, h, i, j, k, l] = inner.0;
        Self([
            a * g + c * h,
            b * g + d * h,
            a * i + c * j,
            b * i + d * j,
            a * k + c * l + e,
            b * k + d * l + f,
        ])
    }

    pub fn apply(self, (x, y): Point) -> Point {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }

    pub fn inverse(self) -> Option<Self> {
        let [a, b, c, d, e, f] = self.0;
        let det = a * d - b * c;
        (det.abs() > 1e-12 && det.is_finite()).then(|| {
            Self([
                d / det,
                -b / det,
                -c / det,
                a / det,
                (c * f - d * e) / det,
                (b * e - a * f) / det,
            ])
        })
    }

    /// The factor by which lengths grow, on average over both axes.
    pub fn growth(self) -> f64 {
        let [a, b, c, d, ..] = self.0;
        (a * d - b * c).abs().sqrt()
    }

    /// The `transform` attribute. An error discards the whole list.
    pub fn parse(text: &str) -> Option<Self> {
        let mut total = Self::ONE;
        let mut rest = text.trim();
        while !rest.is_empty() {
            let (name, tail) = rest.split_once('(')?;
            let (body, tail) = tail.split_once(')')?;
            let v = numbers(body)?;
            let step = match (name.trim(), &v[..]) {
                ("matrix", &[a, b, c, d, e, f]) => Self([a, b, c, d, e, f]),
                ("translate", &[x]) => Self::translate(x, 0.),
                ("translate", &[x, y]) => Self::translate(x, y),
                ("scale", &[s]) => Self::scale(s, s),
                ("scale", &[x, y]) => Self::scale(x, y),
                ("rotate", &[angle]) => Self::rotate(angle),
                ("rotate", &[angle, x, y]) => Self::translate(x, y)
                    .then_inner(Self::rotate(angle))
                    .then_inner(Self::translate(-x, -y)),
                ("skewX", &[angle]) => Self([1., 0., angle.to_radians().tan(), 1., 0., 0.]),
                ("skewY", &[angle]) => Self([1., angle.to_radians().tan(), 0., 1., 0., 0.]),
                _ => return None,
            };
            total = total.then_inner(step);
            rest = tail.trim_start_matches([',', ' ', '\n', '\t', '\r']);
        }
        total.0.iter().all(|n| n.is_finite()).then_some(total)
    }

    fn rotate(degrees: f64) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self([cos, sin, -sin, cos, 0., 0.])
    }
}
