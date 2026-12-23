use super::{
    Computed, Display,
    declaration::Choice,
    token::{Token, escaped},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Position {
    Static,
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
            (Self::Static, _) => Self::Static,
            (Self::Absolute | Self::AbsoluteInline, false) => Self::Absolute,
            (Self::Absolute | Self::AbsoluteInline, true) => Self::AbsoluteInline,
            (Self::Fixed | Self::FixedInline, false) => Self::Fixed,
            (Self::Fixed | Self::FixedInline, true) => Self::FixedInline,
        }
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
    pub(crate) fn positioned(&self) -> bool {
        self.position != Position::Static
            && !matches!(self.display, Display::Contents | Display::None)
    }
}
