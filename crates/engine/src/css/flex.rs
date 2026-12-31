//! Rarely used flex values share one owned extension. Ordinary elements
//! keep their inline geometry and pay only for a missing pointer.
use super::{
    Computed, Length,
    declaration::{Choice, Specified},
    units::Measure,
};

mod flow;
mod parse;
#[cfg(test)]
mod tests;
mod values;
pub(super) use parse::{align, keyword, wide};
pub(crate) use values::{Align, Basis, Content, Direction, Flex, Wrap};
use values::{INITIAL, Size};

#[derive(Clone, Copy)]
pub(super) enum Property {
    // Row then column. A longhand leaves the other axis untouched.
    Gap([Option<Choice<Measure>>; 2]),
    Justify(Choice<Content>),
    Items(Choice<Align>),
    Own(Choice<Align>),
    Order(Choice<i32>),
    Grow(Choice<f64>),
    Shrink(Choice<f64>),
    Basis(Choice<Size>),
    // A missing component keeps the earlier value. The shorthand sets both.
    Flow(Option<Choice<Direction>>, Option<Choice<Wrap>>),
    Lines(Choice<Content>),
    /// Both axes, the lines first.
    Contents(Choice<Content>, Choice<Content>),
    // The shorthand always replaces all three.
    Factors(Choice<f64>, Choice<f64>, Choice<Size>),
}

#[derive(Default)]
pub(super) struct Draft {
    gap: [Choice<Measure>; 2],
    justify: Choice<Content>,
    items: Choice<Align>,
    own: Choice<Align>,
    order: Choice<i32>,
    grow: Choice<f64>,
    shrink: Choice<f64>,
    basis: Choice<Size>,
    direction: Choice<Direction>,
    wrap: Choice<Wrap>,
    lines: Choice<Content>,
    pub(super) grid: Option<Box<super::grid::Draft>>,
}

impl Property {
    fn resets(self) -> bool {
        use Choice::Initial;
        match self {
            Self::Gap(pair) => pair.iter().flatten().all(|v| matches!(v, Initial)),
            Self::Justify(v) | Self::Lines(v) => matches!(v, Initial),
            Self::Items(v) | Self::Own(v) => matches!(v, Initial),
            Self::Order(v) => matches!(v, Initial),
            Self::Grow(v) | Self::Shrink(v) => matches!(v, Initial),
            Self::Basis(v) => matches!(v, Initial),
            Self::Flow(a, b) => {
                a.is_none_or(|v| matches!(v, Initial)) && b.is_none_or(|v| matches!(v, Initial))
            }
            Self::Contents(a, b) => matches!((a, b), (Initial, Initial)),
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
            Self::Order(v) => draft.order = v,
            Self::Grow(v) => draft.grow = v,
            Self::Shrink(v) => draft.shrink = v,
            Self::Basis(v) => draft.basis = v,
            Self::Flow(direction, wrap) => {
                draft.direction = direction.unwrap_or(draft.direction);
                draft.wrap = wrap.unwrap_or(draft.wrap);
            }
            Self::Lines(v) => draft.lines = v,
            Self::Contents(lines, justify) => {
                (draft.lines, draft.justify) = (lines, justify);
            }
            Self::Factors(grow, shrink, basis) => {
                (draft.grow, draft.shrink, draft.basis) = (grow, shrink, basis);
            }
        }
    }
}

impl Draft {
    pub(super) fn align(&mut self, own: bool, value: Choice<Align>) {
        if own {
            self.own = value;
        } else {
            self.items = value;
        }
    }

    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Option<Box<Flex>> {
        let (first, inherited, parent) = (&INITIAL, parent, parent.flex());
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
            order: self.order.resolve(0, parent.order, |v| v),
            grow: self.grow.resolve(first.grow, parent.grow, |v| v),
            shrink: self.shrink.resolve(first.shrink, parent.shrink, |v| v),
            basis: self.basis.resolve(first.basis, parent.basis, |v| match v {
                Size::Auto => Basis::Auto,
                Size::Content => Basis::Content,
                Size::Length(m) => Basis::Size(length(m)),
            }),
            direction: self
                .direction
                .resolve(first.direction, parent.direction, |v| v),
            wrap: self.wrap.resolve(first.wrap, parent.wrap, |v| v),
            lines: self.lines.resolve(first.lines, parent.lines, |v| v),
            grid: self.grid.and_then(|v| v.resolve(output, inherited, rem)),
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
