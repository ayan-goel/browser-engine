use super::{
    Computed, LineHeight, OverflowWrap, TextAlign, WhiteSpace, WhiteSpaceTrim,
    block_align::Placement,
    declaration::Choice::{self, *},
    line_calc::Calculation,
    space,
    token::{
        Token::{self, *},
        trim,
    },
    units::Measure,
};

mod faces;
use faces::Family;
pub(super) use faces::{Faces, Request};
mod font_shorthand;
mod sizes;
use font_shorthand::{Shorthand, weight};
use sizes::font_size;

pub(super) const INITIAL_SIZE: f64 = 16.;

#[derive(Clone)]
pub(super) enum Height {
    Normal,
    Factor(f64),
    Length(Measure),
    Calc(Calculation),
}

pub(super) struct Text {
    query_width: Option<f64>,
    size: Choice<Measure>,
    height: Choice<Height>,
    pub align: Choice<Placement>,
    bold: Choice<bool>,
    italic: Choice<bool>,
    family: Choice<Family>,
    /// The box's own line. Initial also stops the lines of its ancestors.
    pub underline: Choice<bool>,
    pub white_space: Choice<WhiteSpace>,
    trim: Choice<WhiteSpaceTrim>,
}

impl Text {
    pub fn defaults(name: &str, link: bool, query_width: Option<f64>) -> Self {
        let size = match name {
            "h1" => Some(2.),
            "h2" => Some(1.5),
            "h3" => Some(1.17),
            "h4" => Some(1.),
            "h5" => Some(0.83),
            "h6" => Some(0.67),
            "sub" | "sup" | "small" => Some(1. / 1.2),
            "big" => Some(1.2),
            _ => None,
        };
        let enabled = |yes| if yes { Value(true) } else { Inherit };
        Self {
            query_width,
            size: size.map_or(Inherit, |em| Value(Measure::Em(em))),
            // A raised or lowered line must not stretch its neighbors.
            height: if matches!(name, "sub" | "sup") {
                Value(Height::Normal)
            } else {
                Inherit
            },
            align: Inherit,
            bold: enabled(matches!(
                name,
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "b" | "strong" | "th"
            )),
            italic: enabled(matches!(
                name,
                "i" | "em" | "cite" | "dfn" | "var" | "address"
            )),
            family: if matches!(
                name,
                "pre" | "xmp" | "listing" | "plaintext" | "code" | "samp" | "kbd" | "tt"
            ) {
                Value(Family::Monospace)
            } else {
                Inherit
            },
            underline: enabled(link || matches!(name, "u" | "ins")),
            trim: Initial,
            white_space: if matches!(name, "pre" | "xmp" | "listing" | "plaintext") {
                Value(WhiteSpace::Pre)
            } else {
                Inherit
            },
        }
    }

    pub fn set_named_size(&mut self, px: f64) {
        self.size = Value(Measure::Keyword(px));
    }

    /// Controls keep their own small text whatever surrounds them.
    pub fn control(&mut self, centered: bool) {
        self.reset();
        self.size = Value(Measure::Px(40. / 3.));
        self.family = Initial;
        self.trim = Initial;
        if centered {
            self.align = Value(TextAlign::Center.into());
        }
    }

    /// Quirk: a table starts from the initial text styles.
    pub fn reset(&mut self) {
        self.size = Initial;
        self.height = Initial;
        self.align = Initial;
        self.bold = Initial;
        self.italic = Initial;
        self.underline = Initial;
        self.white_space = Initial;
    }

    fn accepts_height(&self, height: &Choice<Height>) -> bool {
        // The fixture cascade has no viewport fallback for cqw.
        !matches!(height, Value(Height::Calc(calc)) if !calc.supported(self.query_width))
    }

    pub fn resolve(
        &self,
        parent: &Computed,
        inherited: Request,
        rem: f64,
        root: bool,
        wrap: Choice<OverflowWrap>,
        output: &mut Computed,
    ) -> Request {
        let family = self.family.resolve(Family::Serif, inherited.family, |v| v);
        let mut size = self.size.resolve(INITIAL_SIZE, parent.font.size, |n| {
            n.pixels(parent.font.size, rem)
        });
        // A size that goes back to the default follows the default of its
        // family. One that began as a length stays, whatever the family.
        let absolute = match self.size {
            Initial => false,
            Inherit | Value(Measure::Em(_) | Measure::Percent(_)) => inherited.absolute,
            Value(Measure::Keyword(_)) => false,
            Value(Measure::Px(_) | Measure::Rem(_)) => true,
        };
        if !absolute {
            size *= match self.size {
                Initial | Value(Measure::Keyword(_)) => family.default_scale(),
                _ => family.default_scale() / inherited.family.default_scale(),
            };
        }
        let request = Request {
            family,
            bold: self.bold.resolve(false, inherited.bold, |v| v),
            italic: self.italic.resolve(false, inherited.italic, |v| v),
            absolute,
        };
        output.font = request.select(size);
        let mode = self
            .white_space
            .resolve(WhiteSpace::Normal, parent.white_space(), |v| v);
        let trim = self
            .trim
            .resolve(WhiteSpaceTrim::default(), parent.white_space_trim(), |v| v);
        output.geometry_mut().spacing = space::Spacing::new(mode, trim);
        // Unitless line-height is inherited as a multiplier. Lengths and
        // percentages freeze at this element's size before inheritance.
        let rem = if root { size } else { rem };
        let height = match &self.height {
            Value(Height::Length(n)) => LineHeight::Px(n.pixels(size, rem)),
            Value(Height::Calc(calc)) => calc.resolve(size, rem, self.query_width),
            Value(Height::Factor(n)) => LineHeight::Factor(*n),
            Value(Height::Normal) | Initial => LineHeight::Normal,
            Inherit => parent.computed_line_height(),
        };
        let align = self
            .align
            .resolve(TextAlign::Start.into(), parent.placement(), |v| v);
        let wrap = wrap.resolve(OverflowWrap::Normal, parent.overflow_wrap(), |v| v);
        output.set_line(height, align, wrap);
        request
    }
}

pub(super) enum TextProperty {
    Font(Shorthand),
    RevertFont,
    Size(Choice<Measure>),
    LineHeight(Choice<Height>),
    Align(Choice<TextAlign>),
    Bold(Choice<bool>),
    Italic(Choice<bool>),
    Family(Choice<Family>),
    WhiteSpace(Choice<WhiteSpace>, Choice<WhiteSpaceTrim>),
    Trim(Choice<WhiteSpaceTrim>),
}

impl TextProperty {
    pub fn apply(&self, text: &mut Text, element: &str) {
        match *self {
            Self::Font(ref font) => font.apply(text),
            Self::RevertFont => {
                let ua = Text::defaults(element, false, text.query_width);
                text.size = ua.size;
                text.height = ua.height;
                text.bold = ua.bold;
                text.italic = ua.italic;
                text.family = ua.family;
            }
            Self::Size(value) => text.size = value,
            Self::LineHeight(ref value) if !text.accepts_height(value) => {}
            Self::LineHeight(ref value) => text.height = value.clone(),
            Self::Align(value) => text.align = value.placed(),
            Self::Bold(value) => text.bold = value,
            Self::Italic(value) => text.italic = value,
            Self::Family(value) => text.family = value,
            Self::WhiteSpace(mode, trim) => {
                text.white_space = mode;
                text.trim = trim;
            }
            Self::Trim(value) => text.trim = value,
        }
    }

    pub fn parse(name: &str, tokens: &[Token<'_>], faces: &Faces) -> Option<Self> {
        let toggle = |on, off| Choice::parse(tokens, true, |v| keyword(v, on, off));
        Some(match name {
            "font" => return Shorthand::parse(tokens, faces),
            "font-size" => Self::Size(Choice::parse(tokens, true, font_size)?),
            "line-height" => Self::LineHeight(Choice::parse(tokens, true, Height::parse)?),
            "text-align" => Self::Align(TextAlign::parse(tokens)?),
            "font-weight" => Self::Bold(Choice::parse(tokens, true, weight)?),
            "font-style" => Self::Italic(toggle("italic", "normal")?),
            "font-family" => Self::Family(Choice::parse(tokens, true, |v| faces.family(v))?),
            "white-space" => {
                let (mode, trim) = space::shorthand(tokens)?;
                Self::WhiteSpace(mode, trim)
            }
            "white-space-trim" => Self::Trim(Choice::parse(tokens, false, space::longhand)?),
            _ => return None,
        })
    }
}

fn keyword(tokens: &[Token<'_>], on: &str, off: &str) -> Option<bool> {
    match tokens {
        [Name(s)] if s.eq_ignore_ascii_case(on) => Some(true),
        [Name(s)] if s.eq_ignore_ascii_case(off) => Some(false),
        _ => None,
    }
}
