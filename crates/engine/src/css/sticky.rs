//! Shared physical insets for relative blocks and sticky headers.
use super::{
    Computed, Display, Edges, Float, Length, Position,
    declaration::{Choice, Specified},
    dimensions::{Size, edge},
    edges::{Sides, Target, side},
    flex::{keyword, wide},
    token::Token,
    units::Measure,
};

pub(super) enum Property {
    Insets(Box<Sides<Size>>),
    Level(Choice<i32>),
}

impl Property {
    pub fn parse(name: &str, values: &[Token<'_>]) -> Option<Self> {
        if name == "z-index" {
            if let Some(value) = wide(values) {
                return Some(Self::Level(value));
            }
            if keyword(values, &[("auto", ())]).is_some() {
                return Some(Self::Level(Choice::Initial));
            }
            let [Token::Number(n, "")] = values else {
                return None;
            };
            // Negative levels require a separate phase behind normal flow.
            return (n.fract() == 0. && (0.0..=f64::from(i32::MAX)).contains(n))
                .then_some(Self::Level(Choice::Value(*n as i32)));
        }
        // Unknown inset suffixes must fail even for a pending variable.
        // Treating one as the full shorthand would unset all four sides.
        let target = match name {
            "inset" => Target::All,
            _ => match name.strip_prefix("inset-") {
                Some(suffix) => Target::logical(suffix)?,
                None => Target::One(side(name)?),
            },
        };
        let sides = if let Some(choice) = wide(values) {
            match target {
                Target::One(i) => Sides::One(i, choice),
                Target::Pair(indices) => Sides::Pair(indices, [choice; 2]),
                Target::All => Sides::All([choice; 4]),
            }
        } else {
            target.parse(values, |v| {
                keyword(v, &[("auto", Size::Auto)]).or_else(|| edge(v, false))
            })?
        };
        Some(Self::Insets(Box::new(sides)))
    }

    pub fn apply(&self, style: &mut Specified) {
        let draft = &mut style.visual.get_or_insert_with(Default::default).sticky;
        match self {
            Self::Level(value) => draft.level = *value,
            Self::Insets(values) => {
                let sides = draft.insets.get_or_insert_with(Default::default);
                values.apply(sides);
                // Sticky headers have no scrollport height in this API.
                // Leave their last supported top intact when the winning
                // relative offset depends on a percentage or calculation.
                draft.top = match sides[0] {
                    Choice::Value(Size::Length(Measure::Percent(_)) | Size::Calc { .. }) => {
                        draft.top
                    }
                    Choice::Value(Size::Length(n)) => Choice::Value(n),
                    Choice::Inherit => Choice::Inherit,
                    _ => Choice::Initial,
                };
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Draft {
    top: Choice<Measure>,
    level: Choice<i32>,
    insets: Option<Box<[Choice<Size>; 4]>>,
}

impl Draft {
    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Offsets {
        let insets = self.insets.and_then(|sides| {
            let values = Edges::from(*sides).resolve(parent.insets(), |value, inherited| {
                value.resolve(Length::Auto, inherited, |size| {
                    size.resolve(output.font.size, rem)
                })
            });
            (values != Edges::all(Length::Auto)).then(|| Box::new(values))
        });
        Offsets {
            insets,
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
    insets: Option<Box<Edges<Length>>>,
}

impl Computed {
    pub(crate) fn sticky(&self) -> bool {
        self.position == Position::Sticky
            && self.display == Display::Block
            && self.float() == Float::None
    }

    pub(crate) fn insets(&self) -> Edges<Length> {
        self.effects()
            .and_then(|v| v.sticky.insets.as_deref())
            .copied()
            .unwrap_or(Edges::all(Length::Auto))
    }

    pub(crate) fn top(&self) -> Option<f64> {
        self.effects().and_then(|v| v.sticky.top)
    }

    pub(crate) fn stack_level(&self) -> i32 {
        self.effects().map_or(0, |v| v.sticky.level)
    }
}
