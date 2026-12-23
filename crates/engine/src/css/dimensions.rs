use super::{
    BoxSizing, Computed,
    calc::Sum,
    declaration::Choice::{self, *},
    edges::{Edges, Sides, side},
    lengths::BoxLengths,
    token::Token::{self, Function, Name},
    units::Measure,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    Auto,
    Px(f64),
    /// Percentages are in CSS units. A value of 100 fills the containing block.
    Percent(f64),
    /// Mixed edges retain the range restriction until the containing width is known.
    Calc {
        px: f64,
        percent: f64,
        nonnegative: bool,
    },
}

#[derive(Clone, Copy)]
pub(super) enum Size {
    Auto,
    Length(Measure),
    Calc { sum: Sum, nonnegative: bool },
}

fn size(tokens: &[Token<'_>]) -> Option<Size> {
    match tokens {
        [Name(s)] if s.eq_ignore_ascii_case("auto") => Some(Size::Auto),
        _ => Measure::nonnegative(tokens).map(Size::Length),
    }
}

fn edge(tokens: &[Token<'_>], padding: bool) -> Option<Size> {
    match tokens {
        [Function(name, args)] if name.eq_ignore_ascii_case("calc") => Some(Size::Calc {
            sum: Sum::parse(args)?,
            nonnegative: padding,
        }),
        _ if padding => Measure::nonnegative(tokens).map(Size::Length),
        [Name(_)] => size(tokens),
        [token] => Measure::parse(*token).map(Size::Length),
        _ => None,
    }
}

pub(super) struct Dimensions {
    width: Choice<Size>,
    height: Choice<Size>,
    margin: [Choice<Size>; 4],
    padding: [Choice<Size>; 4],
}

impl Dimensions {
    pub fn defaults(name: &str) -> Self {
        let mut margin = [Initial; 4];
        let mut padding = [Initial; 4];
        let px = |n| Value(Size::Length(Measure::Px(n)));
        let vertical = match name {
            "body" => {
                margin = [px(8.); 4];
                None
            }
            "p" | "pre" => Some(1.),
            "ol" | "ul" => {
                padding[3] = px(40.);
                Some(1.)
            }
            "blockquote" => {
                margin = [px(40.); 4];
                Some(1.)
            }
            "h1" => Some(0.67),
            "h2" => Some(0.83),
            "h3" => Some(1.),
            "h4" => Some(1.33),
            "h5" => Some(1.67),
            "h6" => Some(2.33),
            _ => None,
        };
        if let Some(n) = vertical {
            margin[0] = Value(Size::Length(Measure::Em(n)));
            margin[2] = margin[0];
        }
        Self {
            width: Initial,
            height: Initial,
            margin,
            padding,
        }
    }

    pub fn resolve(&self, parent: &Computed, rem: f64, sizing: BoxSizing, output: &mut Computed) {
        let em = output.font.size;
        let length = |m: Measure| match m {
            Measure::Percent(n) => Length::Percent(n),
            _ => Length::Px(m.pixels(em, rem)),
        };
        let size = |value| match value {
            Size::Auto => Length::Auto,
            Size::Length(m) => length(m),
            Size::Calc { sum, nonnegative } => sum.resolve(em, rem, nonnegative),
        };
        let edge = |v: Choice<Size>, parent| v.resolve(Length::Px(0.), parent, size);
        (output.lengths, output.units) = BoxLengths::split(
            sizing,
            self.width.resolve(Length::Auto, parent.width(), size),
            self.height.resolve(Length::Auto, parent.height(), size),
            Edges::from(self.margin).resolve(parent.margin(), edge),
            Edges::from(self.padding).resolve(parent.padding(), edge),
        );
    }
}

pub(super) enum DimensionProperty {
    Width(Choice<Size>),
    Height(Choice<Size>),
    Margin(Sides<Size>),
    Padding(Sides<Size>),
}

impl DimensionProperty {
    pub fn parse(name: &str, values: &[Token<'_>]) -> Option<Self> {
        let (name, index) = match name.split_once('-') {
            Some((name, edge)) => (name, Some(side(edge)?)),
            None => (name, None),
        };
        Some(match name {
            "width" if index.is_none() => Self::Width(Choice::parse(values, false, size)?),
            "height" if index.is_none() => Self::Height(Choice::parse(values, false, size)?),
            "margin" => Self::Margin(Sides::parse(index, values, |v| edge(v, false))?),
            "padding" => Self::Padding(Sides::parse(index, values, |v| edge(v, true))?),
            _ => return None,
        })
    }

    pub fn apply(&self, style: &mut Dimensions) {
        match self {
            Self::Width(v) => style.width = *v,
            Self::Height(v) => style.height = *v,
            Self::Margin(v) => v.apply(&mut style.margin),
            Self::Padding(v) => v.apply(&mut style.padding),
        }
    }
}
