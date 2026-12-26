//! The sides whose floats an element starts below.
use super::token::Token::{self, Name};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sides(u8);

impl Sides {
    pub const NONE: Self = Self(0);
    pub const LEFT: Self = Self(1);
    pub const RIGHT: Self = Self(2);
    pub const BOTH: Self = Self(3);

    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        let [Name(word)] = tokens else {
            return None;
        };
        // Text runs left to right here, so the logical sides are fixed.
        [
            ("none", Self::NONE),
            ("left", Self::LEFT),
            ("right", Self::RIGHT),
            ("both", Self::BOTH),
            ("inline-start", Self::LEFT),
            ("inline-end", Self::RIGHT),
        ]
        .into_iter()
        .find_map(|(name, sides)| word.eq_ignore_ascii_case(name).then_some(sides))
    }

    /// The `clear` attribute of a line break.
    pub(super) fn attribute(value: &str) -> Option<Self> {
        [
            ("all", Self::BOTH),
            ("both", Self::BOTH),
            ("left", Self::LEFT),
            ("right", Self::RIGHT),
        ]
        .into_iter()
        .find_map(|(name, sides)| value.eq_ignore_ascii_case(name).then_some(sides))
    }

    pub fn meets(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    pub fn include(&mut self, other: Self) {
        self.0 |= other.0;
    }
}
