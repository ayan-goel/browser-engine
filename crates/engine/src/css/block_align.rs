//! Alignment that also moves child boxes, which only HTML can ask for. It
//! shares the inherited value of `text-align`, so an author's own
//! `text-align` replaces it for a whole subtree.
use super::{Computed, TextAlign, declaration::Choice};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Placement(u8);

impl From<TextAlign> for Placement {
    fn from(text: TextAlign) -> Self {
        Self(text as u8)
    }
}

impl Placement {
    /// Centers or right-aligns text and boxes. Left needs no value of its
    /// own, since boxes already start there.
    pub const CENTER: Self = Self(5);
    pub const RIGHT: Self = Self(6);

    pub fn from_tag(tag: u8) -> Self {
        Self(tag)
    }

    /// Three bits, stored with the other line tags.
    pub fn tag(self) -> u8 {
        self.0
    }

    pub fn text(self) -> TextAlign {
        use TextAlign::*;
        [Start, Left, Center, Right, End, Center, Right, Start][usize::from(self.0 & 7)]
    }

    pub fn moves_boxes(self) -> bool {
        self.0 >= Self::CENTER.0
    }
}

impl Choice<TextAlign> {
    pub(super) fn placed(self) -> Choice<Placement> {
        match self {
            Self::Initial => Choice::Initial,
            Self::Inherit => Choice::Inherit,
            Self::Value(text) => Choice::Value(text.into()),
        }
    }
}

impl Computed {
    /// The part of a child box's spare width that belongs on its left.
    pub(crate) fn box_share(&self) -> f64 {
        match self.placement() {
            Placement::CENTER => 0.5,
            Placement::RIGHT => 1.,
            _ => 0.,
        }
    }
}
