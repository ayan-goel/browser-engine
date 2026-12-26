use super::{BoxSizing, Computed, Edges, Length};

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
    // Two nibbles keep both axis tags and the sizing mode within the
    // original six bytes alongside the margin and padding tags. An axis
    // needs two bits, so the low nibble also holds the cell alignment.
    pub(super) axes: u8,
    pub(super) sizing: BoxSizing,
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

    fn axes(width: Self, height: Self) -> u8 {
        width as u8 | ((height as u8) << 4)
    }

    fn axis(tag: u8, value: f64) -> Length {
        let unit = [Self::Auto, Self::Px, Self::Percent][usize::from(tag & 3)];
        // Only the tagged component is read for a single-unit dimension.
        unit.expand(Components {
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

    fn unit(self, shift: u32) -> Unit {
        use Unit::*;
        let units = [Auto, Px, Percent, Calc, NonnegativeCalc];
        units[usize::from((self.0 >> shift) & 15)]
    }

    fn expand(self, values: Edges<Components>) -> Edges<Length> {
        Edges {
            top: self.unit(0).expand(values.top),
            right: self.unit(4).expand(values.right),
            bottom: self.unit(8).expand(values.bottom),
            left: self.unit(12).expand(values.left),
        }
    }
}

impl BoxLengths {
    pub(super) fn split(
        sizing: BoxSizing,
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
            axes: Unit::axes(width_unit, height_unit),
            sizing,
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
        Unit::axis(self.geometry().units.axes, self.geometry().lengths.width)
    }

    pub fn height(&self) -> Length {
        Unit::axis(
            self.geometry().units.axes >> 4,
            self.geometry().lengths.height,
        )
    }

    pub fn margin(&self) -> Edges<Length> {
        self.geometry()
            .units
            .margin
            .expand(self.geometry().lengths.margin)
    }

    pub(crate) fn auto_dimensions(&self) -> bool {
        self.geometry().units.axes & BoxUnits::AXES == Unit::axes(Unit::Auto, Unit::Auto)
    }

    #[inline]
    pub(crate) fn block_edges(&self, basis: f64) -> (Edges<Option<f64>>, Edges<f64>) {
        // Default and font-relative edges already hold pixels. Check both
        // tag sets before reading coefficients directly. Mixed units pay
        // this branch and still resolve against the current containing width.
        let pixels = EdgeUnits::new(Edges::all(Unit::Px));
        if self.geometry().units.margin == pixels && self.geometry().units.padding == pixels {
            return (
                self.geometry().lengths.margin.map(|v| Some(v.px)),
                self.geometry().lengths.padding.map(|v| v.px),
            );
        }
        self.resolve_edges(basis)
    }

    fn resolve_edges(&self, basis: f64) -> (Edges<Option<f64>>, Edges<f64>) {
        let resolve = |v: Length| v.pixels(Some(basis));
        (
            self.margin().map(resolve),
            self.padding().map(|v| resolve(v).unwrap_or_default()),
        )
    }

    // Closing a block needs only this side. Carrying it across the subtree
    // would widen the pending visit for every sibling.
    /// Padding and borders on both sides.
    pub(crate) fn horizontal_inset(&self, basis: f64) -> f64 {
        let (_, padding) = self.block_edges(basis);
        padding.left + padding.right + self.border_width.left + self.border_width.right
    }

    pub(crate) fn bottom_margin(&self) -> Length {
        self.geometry()
            .units
            .margin
            .unit(8)
            .expand(self.geometry().lengths.margin.bottom)
    }

    pub fn padding(&self) -> Edges<Length> {
        self.geometry()
            .units
            .padding
            .expand(self.geometry().lengths.padding)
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
