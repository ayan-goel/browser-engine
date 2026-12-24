//! Table properties. Only layout of table roles reads these values.
use super::{
    Computed,
    declaration::{Choice, Specified},
    lengths::BoxUnits,
    table_model::{Spacing, collapse},
    token::{Token, escaped},
    visual::Draft,
};

#[derive(Clone, Copy)]
pub(super) enum Property {
    Vertical(Choice<VerticalAlign>),
    Spacing(Choice<Spacing>),
    Collapse(Choice<bool>),
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        Some(match name {
            "vertical-align" => Self::Vertical(VerticalAlign::parse(tokens)?),
            "border-collapse" => Self::Collapse(collapse(tokens)?),
            "border-spacing" => Self::Spacing(Spacing::parse(tokens)?),
            _ => return None,
        })
    }

    pub fn apply(self, style: &mut Specified) {
        match self {
            Self::Vertical(value) => style.vertical = value,
            Self::Spacing(value) => draft(style).spacing = Some(value),
            Self::Collapse(value) => draft(style).collapse = Some(value),
        }
    }
}

fn draft(style: &mut Specified) -> &mut Draft {
    style.visual.get_or_insert_with(Default::default)
}

/// Cell contents within the cell's used height. An undeclared cell keeps
/// the fixture's original top placement, like a UA rule, while `initial`
/// selects the CSS initial value of baseline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VerticalAlign {
    #[default]
    Top,
    Baseline,
    Middle,
    Bottom,
}

impl VerticalAlign {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        let [Token::Name(word) | Token::EscapedName(word)] = tokens else {
            return None;
        };
        let is = |name| escaped::matches(word, name);
        if is("inherit") {
            return Some(Choice::Inherit);
        }
        if is("initial") || is("unset") {
            return Some(Choice::Initial);
        }
        // Rollback returns to the undeclared placement above.
        [
            ("revert", Self::Top),
            ("revert-layer", Self::Top),
            ("top", Self::Top),
            ("baseline", Self::Baseline),
            ("middle", Self::Middle),
            ("bottom", Self::Bottom),
        ]
        .into_iter()
        .find_map(|(name, value)| is(name).then_some(Choice::Value(value)))
    }

    pub(super) const UNDECLARED: Choice<Self> = Choice::Value(Self::Top);
}

impl BoxUnits {
    /// Bits that hold the two dimension units. Bits 2–3 hold the alignment.
    pub(super) const AXES: u8 = 0b0011_0011;

    fn vertical(&self) -> VerticalAlign {
        use VerticalAlign::*;
        [Top, Baseline, Middle, Bottom][usize::from((self.axes >> 2) & 3)]
    }

    pub(super) fn set_vertical(&mut self, value: VerticalAlign) {
        self.axes = (self.axes & Self::AXES) | ((value as u8) << 2);
    }
}

impl Choice<VerticalAlign> {
    // The computed value is kept on every element so that a cell can
    // inherit explicitly from any parent. It has no effect elsewhere.
    pub(super) fn store(self, parent: &Computed, output: &mut Computed) {
        let value = self.resolve(VerticalAlign::Baseline, parent.vertical_align(), |v| v);
        output.geometry_mut().units.set_vertical(value);
    }
}

impl Computed {
    pub fn vertical_align(&self) -> VerticalAlign {
        self.geometry().units.vertical()
    }
}
