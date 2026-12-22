use super::{Computed, Edges, Length};

// Group the ten tags so each f64 payload doesn't need its own alignment
// padding. Every style owns all coefficients, including on dense calc pages.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BoxLengths {
    width: f64,
    height: f64,
    margin: Edges<Components>,
    padding: Edges<Components>,
    width_unit: Unit,
    height_unit: Unit,
    margin_units: Edges<Unit>,
    padding_units: Edges<Unit>,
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
    Calc { nonnegative: bool },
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
            } => (Self::Calc { nonnegative }, px, percent),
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
            Self::Calc { nonnegative } => Length::Calc {
                px,
                percent,
                nonnegative,
            },
        }
    }
}

impl BoxLengths {
    pub(super) fn new(
        width: Length,
        height: Length,
        margin: Edges<Length>,
        padding: Edges<Length>,
    ) -> Self {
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
        Self {
            width,
            height,
            width_unit,
            height_unit,
            margin: margin.map(|(_, pair)| pair),
            padding: padding.map(|(_, pair)| pair),
            margin_units: margin.map(|(unit, _)| unit),
            padding_units: padding.map(|(unit, _)| unit),
        }
    }
}

impl Computed {
    pub fn width(&self) -> Length {
        self.lengths.width_unit.axis(self.lengths.width)
    }

    pub fn height(&self) -> Length {
        self.lengths.height_unit.axis(self.lengths.height)
    }

    pub fn margin(&self) -> Edges<Length> {
        self.lengths
            .margin_units
            .resolve(self.lengths.margin, Unit::expand)
    }

    pub fn padding(&self) -> Edges<Length> {
        self.lengths
            .padding_units
            .resolve(self.lengths.padding, Unit::expand)
    }
}
