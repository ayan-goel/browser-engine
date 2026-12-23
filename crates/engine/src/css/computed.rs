use super::{
    Display, Edges, Length, ListStyleType, WhiteSpace, WhiteSpaceTrim,
    lengths::{BoxLengths, BoxUnits},
    space::Spacing,
    typography::INITIAL_SIZE,
    units::scale,
};
use crate::layout::Font;

/// Colors use 0xRRGGBBAA, including the alpha byte for transparent backgrounds.
#[derive(Debug, Clone, PartialEq)]
pub struct Computed {
    pub display: Display,
    pub(crate) position: super::Position,
    pub list_style_type: ListStyleType,
    pub(super) lengths: BoxLengths,
    pub(super) units: BoxUnits,
    pub border_width: Edges<f64>,
    pub border_color: u32,
    pub font: Font,
    /// Used layout pixels. Use `computed_line_height()` for the inherited value.
    pub line_height: f64,
    pub(super) line_unit: LineUnit,
    pub(super) line_value: f64,
    pub underline: bool,
    pub(super) spacing: Spacing,
    pub color: u32,
    pub background: u32,
}

impl Default for Computed {
    fn default() -> Self {
        let (lengths, units) = BoxLengths::split(
            super::BoxSizing::ContentBox,
            Length::Auto,
            Length::Auto,
            Edges::all(Length::Px(0.)),
            Edges::all(Length::Px(0.)),
        );
        Self {
            display: Display::Inline,
            position: super::Position::Static,
            list_style_type: ListStyleType::Disc,
            lengths,
            units,
            border_width: Edges::all(0.),
            border_color: 0x000000ff,
            font: Font {
                size: INITIAL_SIZE,
                ..Font::default()
            },
            line_height: LineHeight::Normal.used(INITIAL_SIZE),
            line_unit: LineUnit::Normal,
            line_value: 0.,
            underline: false,
            spacing: Spacing::new(WhiteSpace::Normal, WhiteSpaceTrim::default()),
            color: 0x000000ff,
            background: 0,
        }
    }
}

/// The inherited value before a unitless factor is scaled by the current font.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineHeight {
    Normal,
    Factor(f64),
    Px(f64),
}

impl LineHeight {
    fn used(self, size: f64) -> f64 {
        match self {
            Self::Normal => scale(1.2, size),
            Self::Factor(n) => scale(n, size),
            Self::Px(px) => px,
        }
    }
}

// Store the tag beside the box units. Inferring a factor from pixels
// would lose precision and cannot work for a zero or saturated product.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum LineUnit {
    Normal,
    Factor,
    Px,
}

impl Computed {
    pub fn computed_line_height(&self) -> LineHeight {
        match self.line_unit {
            LineUnit::Normal => LineHeight::Normal,
            LineUnit::Factor => LineHeight::Factor(self.line_value),
            LineUnit::Px => LineHeight::Px(self.line_value),
        }
    }

    pub(super) fn set_line_height(&mut self, height: LineHeight) {
        (self.line_unit, self.line_value) = match height {
            LineHeight::Normal => (LineUnit::Normal, 0.),
            LineHeight::Factor(n) => (LineUnit::Factor, n),
            LineHeight::Px(px) => (LineUnit::Px, px),
        };
        self.line_height = height.used(self.font.size);
    }
}
