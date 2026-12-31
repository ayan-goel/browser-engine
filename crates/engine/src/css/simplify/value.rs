//! Sums and the comparisons between them.
use super::*;

impl Value {
    pub(super) fn each(self, f: impl Fn(Sum) -> Option<Sum>) -> Option<Self> {
        Some(match self {
            Self::One(sum) => Self::One(f(sum)?),
            Self::Extreme { least, of } => Self::Extreme {
                least,
                of: of.into_iter().map(f).collect::<Option<_>>()?,
            },
            Self::Clamp([a, b, c]) => Self::Clamp([f(a)?, f(b)?, f(c)?]),
        })
    }

    /// Adding to a comparison adds to each side of it.
    pub(super) fn plus(self, other: Self) -> Option<Self> {
        match (self, other) {
            (value, Self::One(sum)) | (Self::One(sum), value) => value.each(|v| v.plus(sum)),
            _ => None,
        }
    }

    pub(super) fn times(self, factor: f64) -> Option<Self> {
        let value = match self {
            // A negative factor turns the smallest into the largest.
            Self::Extreme { least, of } => Self::Extreme {
                least: least == (factor >= 0.),
                of,
            },
            Self::Clamp(_) if factor < 0. => return None,
            value => value,
        };
        value.each(|sum| Some(sum.map(|n| n * factor)))
    }

    pub(super) fn number(&self) -> Option<f64> {
        match self {
            Self::One(sum) if !sum.length => Some(sum.number),
            _ => None,
        }
    }

    /// Compare as far as the units allow.
    pub(super) fn extreme(least: bool, args: Vec<Self>) -> Option<Self> {
        let mut of: Vec<Sum> = Vec::new();
        for arg in args {
            match arg {
                Self::One(sum) => of.push(sum),
                Self::Extreme {
                    least: same,
                    of: more,
                } if same == least => of.extend(more),
                _ => return None,
            }
        }
        let length = of.first()?.length;
        if of.iter().any(|sum| sum.length != length) {
            return None;
        }
        let units: Option<Vec<_>> = of.iter().map(|sum| sum.single()).collect();
        if let Some(units) = units
            && units
                .iter()
                .all(|(n, unit)| *unit == units[0].1 || *n == 0.)
        {
            let best = |a: &Sum, b: &Sum| {
                let (a, b) = (
                    a.single().map_or(0., |v| v.0),
                    b.single().map_or(0., |v| v.0),
                );
                a.total_cmp(&b)
            };
            let sum = if least {
                of.into_iter().min_by(best)
            } else {
                of.into_iter().max_by(best)
            };
            return sum.map(Self::One);
        }
        Some(Self::Extreme { least, of })
    }

    pub(super) fn component(self) -> Option<Component<'static>> {
        let args = |sums: Vec<Sum>| {
            let mut out = Vec::new();
            for sum in sums {
                if !out.is_empty() {
                    out.push(Component::Leaf(Delim(',')));
                }
                out.extend(sum.spelled());
            }
            out
        };
        Some(match self {
            Self::One(sum) if !sum.finite() => return None,
            Self::One(sum) => match sum.single() {
                Some((n, unit)) => Component::Leaf(Number(n, unit)),
                None => Component::Nested("calc", sum.spelled()),
            },
            Self::Extreme { least: true, of } => Component::Nested("min", args(of)),
            Self::Extreme { least: false, of } => Component::Nested("max", args(of)),
            Self::Clamp(of) => Component::Nested("clamp", args(of.to_vec())),
        })
    }
}
