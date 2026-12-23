use super::{
    declaration::Choice,
    token::{Token, escaped},
};

/// Retain logical keywords through inheritance. Only layout assumes LTR.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextAlign {
    #[default]
    Start,
    Left,
    Center,
    Right,
    End,
}

impl TextAlign {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        let [Token::Name(word) | Token::EscapedName(word)] = tokens else {
            return None;
        };
        // This inherited property has no UA declarations or author layers
        // in the fixture cascade. Both rollback keywords expose inheritance.
        if ["inherit", "unset", "revert", "revert-layer"]
            .iter()
            .any(|name| escaped::matches(word, name))
        {
            return Some(Choice::Inherit);
        }
        if escaped::matches(word, "initial") {
            return Some(Choice::Initial);
        }
        [
            ("start", Self::Start),
            ("left", Self::Left),
            ("center", Self::Center),
            ("right", Self::Right),
            ("end", Self::End),
        ]
        .into_iter()
        .find_map(|(name, align)| escaped::matches(word, name).then_some(Choice::Value(align)))
    }
}
