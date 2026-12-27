use super::{
    Computed, Display,
    declaration::Choice,
    token::{Token, escaped},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Position {
    Static,
    Relative,
    Sticky,
    Absolute,
    Fixed,
    AbsoluteInline,
    FixedInline,
}

impl Position {
    // Static position depends on the outer role before blockification.
    // Explicit inheritance takes only the parent's positioning scheme.
    pub(super) fn for_display(self, display: Display) -> Self {
        match (self, display.is_inline()) {
            (Self::Static | Self::Relative | Self::Sticky, _) => self,
            (Self::Absolute | Self::AbsoluteInline, false) => Self::Absolute,
            (Self::Absolute | Self::AbsoluteInline, true) => Self::AbsoluteInline,
            (Self::Fixed | Self::FixedInline, false) => Self::Fixed,
            (Self::Fixed | Self::FixedInline, true) => Self::FixedInline,
        }
    }

    pub(super) fn out_of_flow(self) -> bool {
        !matches!(self, Self::Static | Self::Relative | Self::Sticky)
    }

    pub(crate) fn inline_origin(self) -> bool {
        matches!(self, Self::AbsoluteInline | Self::FixedInline)
    }

    pub(crate) fn fixed(self) -> bool {
        matches!(self, Self::Fixed | Self::FixedInline)
    }

    pub(super) fn parse(values: &[Token<'_>]) -> Option<Choice<Self>> {
        let [Token::Name(word) | Token::EscapedName(word)] = values else {
            return None;
        };
        // A single author origin and no layers make both rollback keywords
        // equivalent to the static UA default for this property.
        Some(if escaped::matches(word, "inherit") {
            Choice::Inherit
        } else if ["initial", "unset", "revert", "revert-layer"]
            .iter()
            .any(|v| escaped::matches(word, v))
        {
            Choice::Initial
        } else if escaped::matches(word, "static") {
            Choice::Value(Self::Static)
        } else if escaped::matches(word, "relative") {
            Choice::Value(Self::Relative)
        } else if escaped::matches(word, "sticky") {
            Choice::Value(Self::Sticky)
        } else if escaped::matches(word, "absolute") {
            Choice::Value(Self::Absolute)
        } else if escaped::matches(word, "fixed") {
            Choice::Value(Self::Fixed)
        } else {
            return None;
        })
    }
}

impl Computed {
    pub(crate) fn relative(&self) -> bool {
        self.position == Position::Relative
            && matches!(
                self.display,
                Display::Block | Display::FlowRoot | Display::Flex | Display::Grid
            )
            && self.float() == super::Float::None
    }

    // Only independent jobs leave flow. Sticky boxes retain their place
    // in sibling and intrinsic measurements until final paint ordering.
    pub(crate) fn positioned(&self) -> bool {
        self.position.out_of_flow() && !matches!(self.display, Display::Contents | Display::None)
    }
}
