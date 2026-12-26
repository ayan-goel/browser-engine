//! Sizes of drawings and frames, which come from attributes and not from
//! decoded pixels.
use super::{
    token::{Token::Number, tokenize, trim},
    units::Measure,
};
use std::collections::BTreeMap;

type Attributes = BTreeMap<String, String>;

// Far beyond any page, and small enough that sums of sizes stay exact.
const MAX: f64 = 16_777_216.;
// CSS gives this size to a replaced box that has none of its own.
const DEFAULT: (f64, f64) = (300., 150.);

/// The size a replaced box has before any style applies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Natural {
    pub width: Option<f64>,
    pub height: Option<f64>,
    /// Width over height. Always finite and above zero.
    pub ratio: Option<f64>,
}

impl Natural {
    pub const FRAME: Self = Self {
        width: Some(DEFAULT.0),
        height: Some(DEFAULT.1),
        ratio: None,
    };

    /// Read `width`, `height` and `viewBox` of an `svg` element.
    pub fn drawing(attributes: &Attributes, em: f64, rem: f64) -> Self {
        let side = |name: &str| match length(attributes.get(name)?)? {
            Measure::Percent(_) => None,
            size => Some(size.pixels(em, rem).min(MAX)),
        };
        let (width, height) = (side("width"), side("height"));
        let own = width.zip(height);
        let view = || view(attributes.get("viewBox")?);
        let ratio = own.or_else(view).map(|(w, h)| w / h);
        Self {
            width,
            height,
            ratio: ratio.filter(|r| r.is_finite() && *r > 0.),
        }
    }

    /// The shape that `width` and `height` give an `img` element.
    pub fn attributes(attributes: &Attributes) -> Option<Self> {
        let side = |name: &str| match super::ua::dimension(attributes.get(name)?)? {
            Measure::Px(size) if size > 0. => Some(size),
            _ => None,
        };
        let (width, height) = (side("width")?, side("height")?);
        Some(Self {
            width: Some(width),
            height: Some(height),
            ratio: Some(width / height),
        })
    }

    /// Whether only the shape is known.
    pub fn fills(self) -> bool {
        (self.width, self.height) == (None, None) && self.ratio.is_some()
    }

    pub fn width_at(self, height: f64) -> f64 {
        self.ratio
            .map_or(self.width.unwrap_or(DEFAULT.0), |r| (height * r).min(MAX))
    }

    pub fn height_at(self, width: f64) -> f64 {
        self.ratio
            .map_or(self.height.unwrap_or(DEFAULT.1), |r| (width / r).min(MAX))
    }

    pub fn size(self) -> (f64, f64) {
        match (self.width, self.height) {
            (Some(w), Some(h)) => (w, h),
            (Some(w), None) => (w, self.height_at(w)),
            (None, Some(h)) => (self.width_at(h), h),
            (None, None) => (DEFAULT.0, self.height_at(DEFAULT.0)),
        }
    }
}

/// An SVG length. A bare number counts pixels.
pub(super) fn length(text: &str) -> Option<Measure> {
    // A real length is short. The bound keeps a hostile one from being
    // tokenized again for each layout pass.
    if text.len() > 64 {
        return None;
    }
    let tokens = tokenize(text);
    let [Number(n, unit)] = trim(&tokens) else {
        return None;
    };
    if *n < 0. {
        return None;
    }
    let n = n.min(MAX);
    let scale = match unit.to_ascii_lowercase().as_str() {
        "" => 1.,
        "pt" => 4. / 3.,
        "pc" => 16.,
        "in" => 96.,
        "cm" => 96. / 2.54,
        "mm" => 96. / 25.4,
        _ => return Measure::parse(Number(n, unit)),
    };
    Some(Measure::Px((n * scale).min(MAX)))
}

fn view(text: &str) -> Option<(f64, f64)> {
    if text.len() > 256 {
        return None;
    }
    let mut numbers = text
        .split(|c: char| c.is_ascii_whitespace() || c == ',')
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<f64>().ok().filter(|n| n.is_finite()));
    let mut next = || numbers.next().flatten();
    let (_, _, width, height) = (next()?, next()?, next()?, next()?);
    (numbers.next().is_none() && width > 0. && height > 0.).then_some((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn natural(pairs: &[(&str, &str)]) -> Natural {
        let attributes = pairs.iter().map(|&(k, v)| (k.into(), v.into())).collect();
        Natural::drawing(&attributes, 20., 10.)
    }

    #[test]
    fn a_drawing_reads_its_own_size() {
        let size = |pairs: &[(&str, &str)]| natural(pairs).size();
        assert_eq!(size(&[]), (300., 150.));
        assert_eq!(size(&[("width", "24"), ("height", " 12px ")]), (24., 12.));
        assert_eq!(size(&[("width", "2em"), ("height", "1rem")]), (40., 10.));
        assert_eq!(size(&[("width", "3pt"), ("height", "1in")]), (4., 96.));
        assert_eq!(size(&[("width", "40"), ("viewBox", "0 0 2 1")]), (40., 20.));
        assert_eq!(
            size(&[("height", "40"), ("viewBox", "0,0, 2,1")]),
            (80., 40.)
        );
        assert_eq!(size(&[("viewBox", "0 0 100 100")]), (300., 300.));
        assert_eq!(size(&[("width", "50%"), ("height", "-4")]), (300., 150.));
        assert_eq!(size(&[("width", "40")]), (40., 150.));
        assert!(natural(&[("viewBox", "0 0 4 2")]).fills());
    }

    #[test]
    fn hostile_sizes_stay_finite() {
        for text in [
            "0 0 0 5",
            "0 0 5",
            "0 0 5 5 5",
            "0 0 -1 5",
            "0 0 1e999 1",
            "a b c d",
            "0 0 nan 1",
        ] {
            assert_eq!(natural(&[("viewBox", text)]).ratio, None, "{text}");
        }
        let wide = natural(&[("viewBox", "0 0 1e300 1e-300")]);
        assert_eq!(wide.ratio, None);
        let thin = natural(&[("viewBox", "0 0 1e-150 1e150")]);
        assert_eq!(thin.size(), (300., MAX));
        let huge = natural(&[("width", "1e308in"), ("height", "0")]);
        assert_eq!((huge.size(), huge.ratio), ((MAX, 0.), None));
        assert_eq!(length(&"9".repeat(65)), None);
    }
}
