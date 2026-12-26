//! Table properties. Only layout of table roles reads these values.
use super::{
    Computed,
    declaration::{Choice, Specified},
    inline_shift,
    lengths::BoxUnits,
    table_model::{Spacing, collapse, layout},
    token::{Token, escaped},
    units::Measure,
    visual::Draft,
};

#[derive(Clone, Copy)]
pub(super) enum Property {
    // A length comes with the baseline keyword that it moves.
    Vertical(Choice<VerticalAlign>, Option<Choice<Measure>>),
    Spacing(Choice<Spacing>),
    Collapse(Choice<bool>),
    Fixed(Choice<bool>),
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        Some(match name {
            "vertical-align" => vertical(tokens)?,
            "border-collapse" => Self::Collapse(collapse(tokens)?),
            "table-layout" => Self::Fixed(layout(tokens)?),
            "border-spacing" => Self::Spacing(Spacing::parse(tokens)?),
            _ => return None,
        })
    }

    pub fn apply(self, style: &mut Specified) {
        match self {
            Self::Vertical(value, length) => {
                style.vertical = value;
                inline_shift::set(style, length);
            }
            Self::Spacing(value) => draft(style).spacing = Some(value),
            Self::Collapse(value) => draft(style).collapse = Some(value),
            Self::Fixed(value) => draft(style).fixed = Some(value),
        }
    }
}

fn draft(style: &mut Specified) -> &mut Draft {
    style.visual.get_or_insert_with(Default::default)
}

fn vertical(tokens: &[Token<'_>]) -> Option<Property> {
    if let [token @ Token::Number(..)] = tokens {
        let length = Choice::Value(Measure::parse(*token)?);
        let baseline = Choice::Value(VerticalAlign::Baseline);
        return Some(Property::Vertical(baseline, Some(length)));
    }
    let choice = VerticalAlign::parse(tokens)?;
    let length = matches!(choice, Choice::Inherit).then_some(Choice::Inherit);
    Some(Property::Vertical(choice, length))
}

/// Cell contents within the cell's used height, or an inline box on its
/// line. Baseline is the CSS initial value. The `ua` module gives HTML cells
/// the middle placement of their row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VerticalAlign {
    #[default]
    Baseline,
    Top,
    Middle,
    Bottom,
    Sub,
    Super,
    TextTop,
    TextBottom,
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
        [
            ("top", Self::Top),
            ("baseline", Self::Baseline),
            ("middle", Self::Middle),
            ("bottom", Self::Bottom),
            ("sub", Self::Sub),
            ("super", Self::Super),
            ("text-top", Self::TextTop),
            ("text-bottom", Self::TextBottom),
        ]
        .into_iter()
        .find_map(|(name, value)| is(name).then_some(Choice::Value(value)))
    }
}

impl BoxUnits {
    /// Bits that hold the two dimension units. Bits 2, 3 and 7 hold the
    /// alignment, and bit 6 the list marker position.
    pub(super) const AXES: u8 = 0b0011_0011;

    pub(super) const INSIDE: u8 = 0b0100_0000;

    fn vertical(&self) -> VerticalAlign {
        use VerticalAlign::*;
        let index = (self.axes >> 2) & 3 | (self.axes >> 5) & 4;
        [
            Baseline, Top, Middle, Bottom, Sub, Super, TextTop, TextBottom,
        ][usize::from(index)]
    }

    pub(super) fn set_vertical(&mut self, value: VerticalAlign) {
        let value = value as u8;
        let kept = self.axes & (Self::AXES | Self::INSIDE);
        self.axes = kept | (value & 3) << 2 | (value & 4) << 5;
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
