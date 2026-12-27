use super::{Length, Measure};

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
pub(in crate::css) enum Size {
    Auto,
    Content,
    Length(Measure),
}

/// Main axis of a container. Reversal moves boxes and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Row,
    RowReverse,
    Column,
    ColumnReverse,
}

impl Direction {
    pub fn vertical(self) -> bool {
        matches!(self, Self::Column | Self::ColumnReverse)
    }

    pub fn reversed(self) -> bool {
        matches!(self, Self::RowReverse | Self::ColumnReverse)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wrap {
    None,
    Forward,
    Reverse,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Flex {
    // Normal gaps are zero in both supported layout modes.
    pub(super) row_gap: Length,
    pub(super) column_gap: Length,
    pub justify: Content,
    pub items: Align,
    pub own: Align,
    pub order: i32,
    pub grow: f64,
    pub shrink: f64,
    pub basis: Basis,
    pub direction: Direction,
    pub wrap: Wrap,
    // Distribution of completed lines across the container.
    pub lines: Content,
    // Explicit grid values, absent on every element that sets none.
    pub(in crate::css) grid: Option<Box<crate::css::grid::Grid>>,
}

pub(super) static INITIAL: Flex = Flex {
    row_gap: Length::Px(0.),
    column_gap: Length::Px(0.),
    justify: Content::Normal,
    items: Align::Normal,
    own: Align::Auto,
    order: 0,
    grow: 0.,
    shrink: 1.,
    basis: Basis::Auto,
    direction: Direction::Row,
    wrap: Wrap::None,
    lines: Content::Normal,
    grid: None,
};
