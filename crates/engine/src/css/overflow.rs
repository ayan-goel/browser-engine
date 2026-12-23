use super::{
    Computed,
    declaration::{Choice, Specified},
    token::{Token, escaped},
};

/// The offline shorthand applies one mode to both physical axes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overflow {
    #[default]
    Visible,
    Hidden,
    Clip,
    Auto,
    Scroll,
}

impl Overflow {
    pub(super) fn parse(values: &[Token<'_>]) -> Option<Choice<Self>> {
        let [Token::Name(word) | Token::EscapedName(word)] = values else {
            return None;
        };
        let matches = |name| escaped::matches(word, name);
        // The fixture cascade has no UA overflow rule or author layers.
        if matches("inherit") {
            return Some(Choice::Inherit);
        }
        if ["initial", "unset", "revert", "revert-layer"]
            .into_iter()
            .any(matches)
        {
            return Some(Choice::Initial);
        }
        [
            ("visible", Self::Visible),
            ("hidden", Self::Hidden),
            ("clip", Self::Clip),
            ("auto", Self::Auto),
            ("scroll", Self::Scroll),
        ]
        .into_iter()
        .find_map(|(name, mode)| matches(name).then_some(Choice::Value(mode)))
    }
}

impl Choice<Overflow> {
    pub(super) fn apply(self, style: &mut Specified) {
        // A visible reset only needs storage if an earlier effect exists.
        if style.visual.is_some() || !matches!(self, Self::Initial | Self::Value(Overflow::Visible))
        {
            style.visual.get_or_insert_with(Default::default).overflow = self;
        }
    }
}

impl Computed {
    pub fn overflow(&self) -> Overflow {
        self.effects().map_or(Overflow::Visible, |v| v.overflow)
    }
}
