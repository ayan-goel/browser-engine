use super::{
    declaration::Choice,
    token::{Token, escaped},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Float {
    #[default]
    None,
    Left,
    Right,
}

impl Float {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        let [Token::Name(s) | Token::EscapedName(s)] = tokens else {
            return None;
        };
        // There are no author layers or UA floats in this fixture cascade.
        // Rolling back this non-inherited property therefore yields none.
        if escaped::matches(s, "inherit") {
            Some(Choice::Inherit)
        } else if ["initial", "unset", "revert", "revert-layer"]
            .iter()
            .any(|v| escaped::matches(s, v))
        {
            Some(Choice::Initial)
        } else if escaped::matches(s, "none") {
            Some(Choice::Value(Self::None))
        } else if escaped::matches(s, "left") {
            Some(Choice::Value(Self::Left))
        } else if escaped::matches(s, "right") {
            Some(Choice::Value(Self::Right))
        } else {
            None
        }
    }
}
