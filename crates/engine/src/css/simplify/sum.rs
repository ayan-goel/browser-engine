//! One linear combination of units.
use super::*;

impl Sum {
    pub(super) fn number(number: f64) -> Self {
        Self {
            number,
            ..Self::default()
        }
    }

    pub(super) fn parse(n: f64, unit: &str) -> Option<Self> {
        let mut sum = Self {
            length: true,
            ..Self::default()
        };
        let (n, unit) = units::replace(n, unit).unwrap_or((n, unit));
        match unit.to_ascii_lowercase().as_str() {
            "" => return Some(Self::number(n)),
            "%" => (sum.percent, sum.relative) = (n, true),
            "em" => sum.em = n,
            "rem" => sum.rem = n,
            unit => match units::Measure::parse(Number(n, unit))? {
                units::Measure::Px(px) => sum.px = px,
                _ => return None,
            },
        }
        Some(sum)
    }

    pub(super) fn map(self, f: impl Fn(f64) -> f64) -> Self {
        Self {
            number: f(self.number),
            px: f(self.px),
            em: f(self.em),
            rem: f(self.rem),
            percent: f(self.percent),
            length: self.length,
            relative: self.relative,
        }
    }

    pub(super) fn plus(self, other: Self) -> Option<Self> {
        (self.length == other.length).then_some(Self {
            number: self.number + other.number,
            px: self.px + other.px,
            em: self.em + other.em,
            rem: self.rem + other.rem,
            percent: self.percent + other.percent,
            length: self.length,
            relative: self.relative || other.relative,
        })
    }

    /// The value and unit when at most one unit takes part.
    pub(super) fn single(self) -> Option<(f64, &'static str)> {
        if !self.length {
            return Some((self.number, ""));
        }
        let parts = self.parts();
        match parts.as_slice() {
            [] => Some((0., "px")),
            [one] => Some(*one),
            _ => None,
        }
    }

    pub(super) fn parts(self) -> Vec<(f64, &'static str)> {
        [
            (self.percent, "%"),
            (self.px, "px"),
            (self.em, "em"),
            (self.rem, "rem"),
        ]
        .into_iter()
        .filter(|(n, unit)| *n != 0. || *unit == "%" && self.relative)
        .collect()
    }

    pub(super) fn finite(self) -> bool {
        [self.number, self.px, self.em, self.rem, self.percent]
            .iter()
            .all(|n| n.is_finite())
    }

    /// `a% + bpx - cem`, as a hand-written sum would look.
    pub(super) fn spelled(self) -> Vec<Component<'static>> {
        if let Some((n, unit)) = self.single() {
            return vec![Component::Leaf(Number(n, unit))];
        }
        let mut out = Vec::new();
        for (i, (n, unit)) in self.parts().into_iter().enumerate() {
            let mut n = n;
            if i > 0 {
                let sign = if n < 0. { '-' } else { '+' };
                n = n.abs();
                out.extend([Space, Delim(sign), Space].map(Component::Leaf));
            }
            out.push(Component::Leaf(Number(n, unit)));
        }
        out
    }
}
