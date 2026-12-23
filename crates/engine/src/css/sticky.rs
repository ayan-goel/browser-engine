use super::{
    Computed, Display, Float, Position,
    declaration::{Choice, Specified},
    token::{Token, escaped},
    units::Measure,
};

#[derive(Clone, Copy)]
pub(super) enum Property {
    Top(Choice<Measure>),
    Level(Choice<i32>),
}

impl Property {
    pub fn parse(name: &str, values: &[Token<'_>]) -> Option<Self> {
        let [token] = values else { return None };
        if let Token::Name(word) | Token::EscapedName(word) = token {
            let inherit = escaped::matches(word, "inherit");
            if !inherit
                && !["initial", "unset", "revert", "revert-layer", "auto"]
                    .iter()
                    .any(|s| escaped::matches(word, s))
            {
                return None;
            }
            // With no UA offsets or levels, rollback selects auto.
            return Some(if name == "top" {
                Self::Top(if inherit {
                    Choice::Inherit
                } else {
                    Choice::Initial
                })
            } else {
                Self::Level(if inherit {
                    Choice::Inherit
                } else {
                    Choice::Initial
                })
            });
        }
        if name == "top" {
            let value = Measure::parse(*token)?;
            // Percentage insets need a scrollport height absent from layout.
            return (!matches!(value, Measure::Percent(_)))
                .then_some(Self::Top(Choice::Value(value)));
        }
        let Token::Number(n, "") = *token else {
            return None;
        };
        // Negative levels would need a separate phase behind ordinary flow.
        (n.fract() == 0. && (0.0..=f64::from(i32::MAX)).contains(&n))
            .then_some(Self::Level(Choice::Value(n as i32)))
    }

    pub fn apply(self, style: &mut Specified) {
        if style.visual.is_none()
            && matches!(
                self,
                Self::Top(Choice::Initial) | Self::Level(Choice::Initial)
            )
        {
            return;
        }
        let draft = &mut style.visual.get_or_insert_with(Default::default).sticky;
        match self {
            Self::Top(value) => draft.top = value,
            Self::Level(value) => draft.level = value,
        }
    }
}

#[derive(Default)]
pub(super) struct Draft {
    top: Choice<Measure>,
    level: Choice<i32>,
}

impl Draft {
    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Offsets {
        Offsets {
            top: self.top.resolve(None, parent.top(), |n| {
                Some(n.pixels(output.font.size, rem))
            }),
            level: self.level.resolve(0, parent.stack_level(), |n| n),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Offsets {
    top: Option<f64>,
    level: i32,
}

impl Computed {
    pub(crate) fn sticky(&self) -> bool {
        self.position == Position::Sticky
            && self.display == Display::Block
            && self.float() == Float::None
    }

    pub(crate) fn top(&self) -> Option<f64> {
        self.effects().and_then(|v| v.sticky.top)
    }

    pub(crate) fn stack_level(&self) -> i32 {
        self.effects().map_or(0, |v| v.sticky.level)
    }
}
