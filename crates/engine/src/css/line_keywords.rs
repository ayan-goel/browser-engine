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

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OverflowWrap {
    #[default]
    Normal,
    Anywhere,
    BreakWord,
}

impl OverflowWrap {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        inherited(
            tokens,
            [
                ("normal", Self::Normal),
                ("anywhere", Self::Anywhere),
                ("break-word", Self::BreakWord),
            ],
        )
    }
}

impl TextAlign {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        inherited(
            tokens,
            [
                ("start", Self::Start),
                ("left", Self::Left),
                ("center", Self::Center),
                ("right", Self::Right),
                ("end", Self::End),
            ],
        )
    }
}

pub(super) fn inherited<T, const N: usize>(
    tokens: &[Token<'_>],
    names: [(&str, T); N],
) -> Option<Choice<T>> {
    let [Token::Name(word) | Token::EscapedName(word)] = tokens else {
        return None;
    };
    // Rollback reaches the parent's computed value because these properties
    // have no UA value. The `ua` module handles text-align before this.
    if ["inherit", "unset", "revert", "revert-layer"]
        .iter()
        .any(|name| escaped::matches(word, name))
    {
        return Some(Choice::Inherit);
    }
    if escaped::matches(word, "initial") {
        return Some(Choice::Initial);
    }
    names
        .into_iter()
        .find_map(|(name, value)| escaped::matches(word, name).then_some(Choice::Value(value)))
}
