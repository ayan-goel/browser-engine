use super::{Computed, Edges, Length};

// Keep the aligned coefficients separate so the box and line-height tags
// can share the same eight bytes on 64-bit hosts.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BoxLengths {
    width: f64,
    height: f64,
    margin: Edges<Components>,
    padding: Edges<Components>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct BoxUnits {
    width: Unit,
    height: Unit,
    margin: EdgeUnits,
    padding: EdgeUnits,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Components {
    px: f64,
    percent: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Unit {
    Auto,
    Px,
    Percent,
    Calc,
    NonnegativeCalc,
}

impl Unit {
    fn split(length: Length) -> (Self, Components) {
        let (unit, px, percent) = match length {
            Length::Auto => (Self::Auto, 0., 0.),
            Length::Px(n) => (Self::Px, n, 0.),
            Length::Percent(n) => (Self::Percent, 0., n),
            Length::Calc {
                px,
                percent,
                nonnegative,
            } => {
                let unit = if nonnegative {
                    Self::NonnegativeCalc
                } else {
                    Self::Calc
                };
                (unit, px, percent)
            }
        };
        (unit, Components { px, percent })
    }

    fn axis(self, value: f64) -> Length {
        // Only the tagged component is read for a single-unit dimension.
        self.expand(Components {
            px: value,
            percent: value,
        })
    }

    fn expand(self, Components { px, percent }: Components) -> Length {
        match self {
            Self::Auto => Length::Auto,
            Self::Px => Length::Px(px),
            Self::Percent => Length::Percent(percent),
            Self::Calc | Self::NonnegativeCalc => Length::Calc {
                px,
                percent,
                nonnegative: self == Self::NonnegativeCalc,
            },
        }
    }
}

// Four nibbles preserve all five unit tags, even for zero coefficients.
// The private constructor and the table use the same Unit discriminants.
#[derive(Clone, Copy, Debug, PartialEq)]
struct EdgeUnits(u16);

impl EdgeUnits {
    fn new(edges: Edges<Unit>) -> Self {
        let Edges {
            top,
            right,
            bottom,
            left,
        } = edges.map(|unit| unit as u16);
        Self(top | (right << 4) | (bottom << 8) | (left << 12))
    }

    fn expand(self, values: Edges<Components>) -> Edges<Length> {
        use Unit::*;
        let units = [Auto, Px, Percent, Calc, NonnegativeCalc];
        let tags = [0, 4, 8, 12].map(|shift| units[usize::from((self.0 >> shift) & 15)]);
        Edges::from(tags).resolve(values, Unit::expand)
    }
}

impl BoxLengths {
    pub(super) fn split(
        width: Length,
        height: Length,
        margin: Edges<Length>,
        padding: Edges<Length>,
    ) -> (Self, BoxUnits) {
        // Width and height have a single coefficient. Reject any future
        // expansion of their grammar here before it can silently lose one.
        let axis = |value| match value {
            Length::Auto => (Unit::Auto, 0.),
            Length::Px(n) => (Unit::Px, n),
            Length::Percent(n) => (Unit::Percent, n),
            Length::Calc { .. } => unreachable!("calculations are restricted to edges"),
        };
        let (width_unit, width) = axis(width);
        let (height_unit, height) = axis(height);
        let margin = margin.map(Unit::split);
        let padding = padding.map(Unit::split);
        let units = BoxUnits {
            width: width_unit,
            height: height_unit,
            margin: EdgeUnits::new(margin.map(|(unit, _)| unit)),
            padding: EdgeUnits::new(padding.map(|(unit, _)| unit)),
        };
        let lengths = Self {
            width,
            height,
            margin: margin.map(|(_, pair)| pair),
            padding: padding.map(|(_, pair)| pair),
        };
        (lengths, units)
    }
}

impl Computed {
    pub fn width(&self) -> Length {
        self.units.width.axis(self.lengths.width)
    }

    pub fn height(&self) -> Length {
        self.units.height.axis(self.lengths.height)
    }

    pub fn margin(&self) -> Edges<Length> {
        self.units.margin.expand(self.lengths.margin)
    }

    pub fn padding(&self) -> Edges<Length> {
        self.units.padding.expand(self.lengths.padding)
    }
}

#[test]
fn every_edge_unit_round_trips_independently_at_zero() {
    use Length::*;
    let units = [
        Auto,
        Px(0.),
        Percent(0.),
        Calc {
            px: 0.,
            percent: 0.,
            nonnegative: false,
        },
        Calc {
            px: 0.,
            percent: 0.,
            nonnegative: true,
        },
    ];
    // Equal coefficients expose a swapped tag or a lost range restriction.
    for top in units {
        for right in units {
            for bottom in units {
                for left in units {
                    let edges = Edges::from([top, right, bottom, left]);
                    let tags = EdgeUnits::new(edges.map(|edge| Unit::split(edge).0));
                    assert_eq!(tags.expand(edges.map(|edge| Unit::split(edge).1)), edges);
                }
            }
        }
    }
}
