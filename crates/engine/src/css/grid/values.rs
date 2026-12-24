use super::{Choice, Token, Tracks};
use crate::css::{
    Align,
    flex::{keyword, wide},
};

/// Most explicit tracks on one axis, and the farthest line that a number
/// can name on either side of the first explicit one.
pub(crate) const MAX_TRACKS: usize = 1000;

/// One edge of an item's area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Line {
    #[default]
    Auto,
    // Counted from one, or from the last explicit line when negative.
    Number(i32),
    Span(u16),
}

/// The axis that automatic placement fills first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Flow {
    #[default]
    Row,
    Column,
}

impl Flow {
    // Dense packing reorders boxes against their source, so a declaration
    // that asks for it must not silently pack sparsely.
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        let value = || keyword(tokens, &[("row", Self::Row), ("column", Self::Column)]);
        wide(tokens).or_else(|| value().map(Choice::Value))
    }
}

/// Container and item values share one allocation. Few elements set both
/// and fewer still set neither.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Grid {
    pub template: [Option<Tracks>; 2],
    pub auto: [Option<Tracks>; 2],
    pub flow: Flow,
    pub lines: [[Line; 2]; 2],
    // Inline axis counterparts of the shared align values.
    pub items: Align,
    pub own: Align,
}

impl Grid {
    /// Whether the element asks for more than the next automatic cell.
    pub fn is_item(&self) -> bool {
        self.lines != [[Line::Auto; 2]; 2] || self.own != Align::Auto
    }
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            template: [None, None],
            auto: [None, None],
            flow: Flow::Row,
            lines: [[Line::Auto; 2]; 2],
            items: Align::Normal,
            own: Align::Auto,
        }
    }
}
