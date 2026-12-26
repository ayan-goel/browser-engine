use super::{
    Display, Edges, Length, ListStyleType, OverflowWrap, TextAlign, WhiteSpace, WhiteSpaceTrim,
    block_align::Placement,
    lengths::BoxLengths,
    space::Spacing,
    typography::INITIAL_SIZE,
    units::scale,
    visual::{Geometry, Model},
};
use crate::layout::Font;

/// Colors use 0xRRGGBBAA, including the alpha byte for transparent backgrounds.
#[derive(Clone, PartialEq)]
pub struct Computed {
    pub display: Display,
    pub(crate) position: super::Position,
    pub list_style_type: ListStyleType,
    pub(super) model: Model,
    pub border_width: Edges<f64>,
    pub border_color: u32,
    pub font: Font,
    /// Used layout pixels. Use `computed_line_height()` for the inherited value.
    pub line_height: f64,
    pub(super) line_value: f64,
    pub underline: bool,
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
            model: Model::Plain(Geometry {
                lengths,
                units,
                line_tags: LineTags::new(
                    LineUnit::Normal,
                    TextAlign::Start.into(),
                    OverflowWrap::Normal,
                ),
                spacing: Spacing::new(WhiteSpace::Normal, WhiteSpaceTrim::default()),
            }),
            border_width: Edges::all(0.),
            border_color: 0x000000ff,
            font: Font {
                size: INITIAL_SIZE,
                ..Font::default()
            },
            line_height: LineHeight::Normal.used(INITIAL_SIZE),
            line_value: 0.,
            underline: false,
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

// Inferring a factor from pixels would lose precision and cannot work
// for a zero or saturated product.
#[derive(Debug, Clone, Copy, PartialEq)]
enum LineUnit {
    Normal,
    Factor,
    Px,
}

// One byte keeps four inherited tags within the existing map bucket.
// The low two bits identify the coefficient followed by three for alignment,
// two for emergency wrapping and the top bit for hidden boxes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct LineTags(u8);

impl LineTags {
    fn new(unit: LineUnit, align: Placement, wrap: OverflowWrap) -> Self {
        Self(unit as u8 | align.tag() << 2 | (wrap as u8) << 5)
    }
}

impl Computed {
    pub fn text_align(&self) -> TextAlign {
        self.placement().text()
    }

    /// The inherited value, which can also move child boxes.
    pub(super) fn placement(&self) -> Placement {
        Placement::from_tag((self.geometry().line_tags.0 >> 2) & 7)
    }

    pub fn overflow_wrap(&self) -> OverflowWrap {
        use OverflowWrap::*;
        [Normal, Anywhere, BreakWord][usize::from((self.geometry().line_tags.0 >> 5) & 3)]
    }

    /// The box keeps its space but neither paints nor takes a hit.
    pub fn hidden(&self) -> bool {
        self.geometry().line_tags.0 & 0x80 != 0
    }

    /// Call after `set_line`, which replaces every tag.
    pub(super) fn set_hidden(&mut self, hidden: bool) {
        self.geometry_mut().line_tags.0 |= u8::from(hidden) << 7;
    }

    pub fn computed_line_height(&self) -> LineHeight {
        use LineUnit::*;
        match [Normal, Factor, Px][usize::from(self.geometry().line_tags.0 & 3)] {
            LineUnit::Normal => LineHeight::Normal,
            LineUnit::Factor => LineHeight::Factor(self.line_value),
            LineUnit::Px => LineHeight::Px(self.line_value),
        }
    }

    pub(super) fn set_line(&mut self, height: LineHeight, align: Placement, wrap: OverflowWrap) {
        let (unit, value) = match height {
            LineHeight::Normal => (LineUnit::Normal, 0.),
            LineHeight::Factor(n) => (LineUnit::Factor, n),
            LineHeight::Px(px) => (LineUnit::Px, px),
        };
        self.geometry_mut().line_tags = LineTags::new(unit, align, wrap);
        self.line_value = value;
        self.line_height = height.used(self.font.size);
    }
}
