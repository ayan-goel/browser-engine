use super::{
    Computed, WhiteSpace,
    declaration::Choice::{self, *},
    line_calc::Calculation,
    token::{
        Token::{self, *},
        escaped, trim,
    },
    units::{Measure, scale},
};
use crate::layout::Font;

pub(super) const INITIAL_SIZE: f64 = 16.;
pub(super) const NORMAL: f64 = 1.2;

#[derive(Clone)]
pub(super) enum Height {
    Factor(f64),
    Length(Measure),
    Calc(Calculation),
}

pub(super) struct Text {
    query_width: Option<f64>,
    size: Choice<Measure>,
    height: Choice<Height>,
    bold: Choice<bool>,
    italic: Choice<bool>,
    mono: Choice<bool>,
    underline: Choice<bool>,
    white_space: Choice<WhiteSpace>,
}

impl Text {
    pub fn defaults(name: &str, link: bool, query_width: Option<f64>) -> Self {
        let heading = match name {
            "h1" => Some(2.),
            "h2" => Some(1.5),
            "h3" => Some(1.17),
            "h4" => Some(1.),
            "h5" => Some(0.83),
            "h6" => Some(0.67),
            _ => None,
        };
        let enabled = |yes| if yes { Value(true) } else { Inherit };
        Self {
            query_width,
            size: heading.map_or(Inherit, |em| Value(Measure::Em(em))),
            height: Inherit,
            bold: enabled(heading.is_some() || matches!(name, "b" | "strong")),
            italic: enabled(matches!(name, "i" | "em")),
            mono: enabled(matches!(name, "pre" | "code" | "samp" | "kbd")),
            underline: enabled(link || name == "u"),
            white_space: if name == "pre" {
                Value(WhiteSpace::Pre)
            } else {
                Inherit
            },
        }
    }

    pub fn resolve(
        &self,
        parent: &Computed,
        factor: Option<f64>,
        rem: f64,
        root: bool,
        output: &mut Computed,
    ) -> Option<f64> {
        let size = self.size.resolve(INITIAL_SIZE, parent.font.size, |n| {
            n.pixels(parent.font.size, rem)
        });
        output.font = Font {
            size,
            bold: self.bold.resolve(false, parent.font.bold, |v| v),
            mono: self.mono.resolve(false, parent.font.mono, |v| v),
            italic: self.italic.resolve(false, parent.font.italic, |v| v),
        };
        output.underline = self.underline.resolve(false, parent.underline, |v| v);
        output.white_space =
            self.white_space
                .resolve(WhiteSpace::Normal, parent.white_space, |v| v);
        // Unitless line-height is inherited as a multiplier. Lengths and
        // percentages freeze at this element's size before inheritance.
        let rem = if root { size } else { rem };
        let (pixels, factor) = match &self.height {
            Value(Height::Length(n)) => (n.pixels(size, rem), None),
            Value(Height::Calc(calc)) => calc.resolve(size, rem, self.query_width),
            Value(Height::Factor(n)) => (scale(*n, size), Some(*n)),
            Initial => (scale(NORMAL, size), Some(NORMAL)),
            Inherit => (
                factor.map_or(parent.line_height, |n| scale(n, size)),
                factor,
            ),
        };
        output.line_height = pixels;
        factor
    }
}

pub(super) enum TextProperty {
    Size(Choice<Measure>),
    LineHeight(Choice<Height>),
    Bold(Choice<bool>),
    Italic(Choice<bool>),
    Mono(Choice<bool>),
    Underline(Choice<bool>),
    WhiteSpace(Choice<WhiteSpace>),
}

impl TextProperty {
    pub fn apply(&self, text: &mut Text) {
        match *self {
            Self::Size(value) => text.size = value,
            // With no viewport in this pass, unresolved cqw declarations
            // cannot displace a supported lower-priority height.
            Self::LineHeight(Value(Height::Calc(ref calc)))
                if !calc.supported(text.query_width) => {}
            Self::LineHeight(ref value) => text.height = value.clone(),
            Self::Bold(value) => text.bold = value,
            Self::Italic(value) => text.italic = value,
            Self::Mono(value) => text.mono = value,
            Self::Underline(value) => text.underline = value,
            Self::WhiteSpace(value) => text.white_space = value,
        }
    }

    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        let toggle = |on, off| Choice::parse(tokens, true, |v| keyword(v, on, off));
        Some(match name {
            "font-size" => Self::Size(Choice::parse(tokens, true, Measure::nonnegative)?),
            "line-height" => Self::LineHeight(Choice::parse(tokens, true, |v| match v {
                [Name(s)] if s.eq_ignore_ascii_case("normal") => Some(Height::Factor(NORMAL)),
                [Number(n, "")] if *n >= 0. => Some(Height::Factor(*n)),
                [Function(name, args)] if name.eq_ignore_ascii_case("calc") => {
                    Calculation::parse(args).map(Height::Calc)
                }
                _ => Measure::nonnegative(v).map(Height::Length),
            })?),
            "font-weight" => Self::Bold(Choice::parse(tokens, true, |v| match v {
                [Number(n, "")] if (1.0..=1000.).contains(n) => Some(*n >= 600.),
                _ => keyword(v, "bold", "normal"),
            })?),
            "font-style" => Self::Italic(toggle("italic", "normal")?),
            "font-family" => Self::Mono(Choice::parse(tokens, true, family)?),
            "text-decoration" | "text-decoration-line" => {
                Self::Underline(toggle("underline", "none")?)
            }
            "white-space" => Self::WhiteSpace(Choice::parse(tokens, true, white_space)?),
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

fn white_space(values: &[Token<'_>]) -> Option<WhiteSpace> {
    use WhiteSpace::*;
    let [Name(first) | EscapedName(first), rest @ ..] = values else {
        return None;
    };
    // Omitted components default to collapse and wrap.
    let is = |word| escaped::matches(first, word);
    match trim(rest) {
        [] if is("normal") || is("collapse") || is("wrap") => Some(Normal),
        [] if is("pre") => Some(Pre),
        [] if is("nowrap") => Some(NoWrap),
        [] if is("pre-line") || is("preserve-breaks") => Some(PreLine),
        [] if is("pre-wrap") || is("preserve") => Some(PreWrap),
        [Name(second) | EscapedName(second)] => {
            let pair = |a, b| {
                (is(a) && escaped::matches(second, b)) || (is(b) && escaped::matches(second, a))
            };
            if pair("collapse", "wrap") {
                Some(Normal)
            } else if pair("collapse", "nowrap") {
                Some(NoWrap)
            } else if pair("preserve-breaks", "wrap") {
                Some(PreLine)
            } else if pair("preserve", "wrap") {
                Some(PreWrap)
            } else {
                pair("preserve", "nowrap").then_some(Pre)
            }
        }
        _ => None,
    }
}

fn family(tokens: &[Token<'_>]) -> Option<bool> {
    let mut selected = None;
    for part in tokens.split(|t| *t == Delim(',')) {
        let name = match trim(part) {
            [Name(s) | Quoted(s)] => s,
            [Name(_), rest @ ..] if rest.iter().all(|v| matches!(v, Name(_) | Space)) => continue,
            _ => return None,
        };
        if selected.is_none() {
            selected = match name.to_ascii_lowercase().as_str() {
                "monospace" | "menlo" => Some(true),
                "serif" | "georgia" => Some(false),
                _ => None,
            };
        }
    }
    selected
}
