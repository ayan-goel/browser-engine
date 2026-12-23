//! Rarely used flex values share one owned extension. Ordinary elements
//! keep their inline geometry and pay only for a missing pointer.
use super::{
    Computed, Length,
    declaration::{Choice, Specified},
    units::Measure,
};

mod parse;
#[cfg(test)]
mod tests;

/// Alignment of a line's items or of one item. Keep flow-relative and
/// flex-relative ends distinct, since only the latter follow a reversal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Align {
    Auto,
    Normal,
    Stretch,
    Start,
    End,
    FlexStart,
    FlexEnd,
    Center,
    Baseline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Content {
    Normal,
    Start,
    End,
    Left,
    Right,
    FlexStart,
    FlexEnd,
    Center,
    Between,
    Around,
    Evenly,
}

/// The main size before flexing. Auto defers to the size property.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Basis {
    Auto,
    Content,
    Size(Length),
}

#[derive(Clone, Copy)]
pub(super) enum Size {
    Auto,
    Content,
    Length(Measure),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Flex {
    // Normal gaps are zero in both supported layout modes.
    row_gap: Length,
    column_gap: Length,
    pub justify: Content,
    pub items: Align,
    pub own: Align,
    pub grow: f64,
    pub shrink: f64,
    pub basis: Basis,
}

static INITIAL: Flex = Flex {
    row_gap: Length::Px(0.),
    column_gap: Length::Px(0.),
    justify: Content::Normal,
    items: Align::Normal,
    own: Align::Auto,
    grow: 0.,
    shrink: 1.,
    basis: Basis::Auto,
};

#[derive(Clone, Copy)]
pub(super) enum Property {
    // Row then column. A longhand leaves the other axis untouched.
    Gap([Option<Choice<Measure>>; 2]),
    Justify(Choice<Content>),
    Items(Choice<Align>),
    Own(Choice<Align>),
    Grow(Choice<f64>),
    Shrink(Choice<f64>),
    Basis(Choice<Size>),
    // The shorthand always replaces all three.
    Factors(Choice<f64>, Choice<f64>, Choice<Size>),
}

#[derive(Default)]
pub(super) struct Draft {
    gap: [Choice<Measure>; 2],
    justify: Choice<Content>,
    items: Choice<Align>,
    own: Choice<Align>,
    grow: Choice<f64>,
    shrink: Choice<f64>,
    basis: Choice<Size>,
}

impl Property {
    fn resets(self) -> bool {
        use Choice::Initial;
        match self {
            Self::Gap(pair) => pair.iter().flatten().all(|v| matches!(v, Initial)),
            Self::Justify(v) => matches!(v, Initial),
            Self::Items(v) | Self::Own(v) => matches!(v, Initial),
            Self::Grow(v) | Self::Shrink(v) => matches!(v, Initial),
            Self::Basis(v) => matches!(v, Initial),
            Self::Factors(..) => matches!(self, Self::Factors(Initial, Initial, Initial)),
        }
    }

    pub fn apply(self, style: &mut Specified) {
        // A reset without an earlier value must not allocate storage.
        let stored = style.visual.as_ref().is_some_and(|v| v.flex.is_some());
        if !stored && self.resets() {
            return;
        }
        let draft = style
            .visual
            .get_or_insert_with(Default::default)
            .flex
            .get_or_insert_with(Default::default);
        match self {
            Self::Gap(pair) => {
                for (slot, value) in draft.gap.iter_mut().zip(pair) {
                    *slot = value.unwrap_or(*slot);
                }
            }
            Self::Justify(v) => draft.justify = v,
            Self::Items(v) => draft.items = v,
            Self::Own(v) => draft.own = v,
            Self::Grow(v) => draft.grow = v,
            Self::Shrink(v) => draft.shrink = v,
            Self::Basis(v) => draft.basis = v,
            Self::Factors(grow, shrink, basis) => {
                (draft.grow, draft.shrink, draft.basis) = (grow, shrink, basis);
            }
        }
    }
}

impl Draft {
    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Option<Box<Flex>> {
        let (first, parent) = (&INITIAL, parent.flex());
        let length = |m| match m {
            Measure::Percent(n) => Length::Percent(n),
            _ => Length::Px(m.pixels(output.font.size, rem)),
        };
        let [row, column] = self.gap;
        let value = Flex {
            row_gap: row.resolve(first.row_gap, parent.row_gap, length),
            column_gap: column.resolve(first.column_gap, parent.column_gap, length),
            justify: self.justify.resolve(first.justify, parent.justify, |v| v),
            items: self.items.resolve(first.items, parent.items, |v| v),
            own: self.own.resolve(first.own, parent.own, |v| v),
            grow: self.grow.resolve(first.grow, parent.grow, |v| v),
            shrink: self.shrink.resolve(first.shrink, parent.shrink, |v| v),
            basis: self.basis.resolve(first.basis, parent.basis, |v| match v {
                Size::Auto => Basis::Auto,
                Size::Content => Basis::Content,
                Size::Length(m) => Basis::Size(length(m)),
            }),
        };
        (value != INITIAL).then(|| Box::new(value))
    }
}

impl Flex {
    // A percentage of an unknown extent contributes nothing, matching the
    // intrinsic pass and an automatic container height.
    pub fn column_gap(&self, width: Option<f64>) -> f64 {
        self.column_gap.pixels(width).unwrap_or_default()
    }

    pub fn row_gap(&self, height: Option<f64>) -> f64 {
        self.row_gap.pixels(height).unwrap_or_default()
    }
}

impl Computed {
    pub(crate) fn flex(&self) -> &Flex {
        self.effects()
            .and_then(|v| v.flex.as_deref())
            .unwrap_or(&INITIAL)
    }
}
