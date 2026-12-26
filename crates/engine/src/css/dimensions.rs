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
    Revert,
    Length(Measure),
    Calc { sum: Sum, nonnegative: bool },
}

impl Size {
    pub(super) fn resolve(self, em: f64, rem: f64) -> Length {
        match self {
            Self::Auto => Length::Auto,
            Self::Revert => unreachable!("only box edges admit rollback"),
            Self::Length(m) => length(m, em, rem),
            Self::Calc { sum, nonnegative } => sum.resolve(em, rem, nonnegative),
        }
    }
}

pub(super) fn length(m: Measure, em: f64, rem: f64) -> Length {
    match m {
        Measure::Percent(n) => Length::Percent(n),
        _ => Length::Px(m.pixels(em, rem)),
    }
}

fn size(tokens: &[Token<'_>]) -> Option<Option<Measure>> {
    match tokens {
        [Name(s)] if s.eq_ignore_ascii_case("auto") => Some(None),
        _ => Measure::nonnegative(tokens).map(Some),
    }
}

pub(super) fn edge(tokens: &[Token<'_>], padding: bool) -> Option<Size> {
    match tokens {
        [Function(name, args)] if name.eq_ignore_ascii_case("calc") => Some(Size::Calc {
            sum: Sum::parse(args)?,
            nonnegative: padding,
        }),
        [Token::Expanded(name, args)] if name.eq_ignore_ascii_case("calc") => Some(Size::Calc {
            sum: Sum::from_tokens(&super::variables::tokens(args)?)?,
            nonnegative: padding,
        }),
        _ if padding => Measure::nonnegative(tokens).map(Size::Length),
        [Name(s)] if s.eq_ignore_ascii_case("auto") => Some(Size::Auto),
        [token] => Measure::parse(*token).map(Size::Length),
        _ => None,
    }
}

fn edges(suffix: Option<&str>, values: &[Token<'_>], padding: bool) -> Option<Sides<Size>> {
    let parse = |part: &[Token<'_>]| match values {
        [Name(s)] if s.eq_ignore_ascii_case("revert") || s.eq_ignore_ascii_case("revert-layer") => {
            Some(Size::Revert)
        }
        _ => edge(part, padding),
    };
    // Only horizontal LTR is supported. Normalize before cascading so
    // a physical declaration can still win either half of a logical pair.
    let index = match suffix {
        Some("inline") => return Sides::pair([3, 1], values, parse),
        Some("block") => return Sides::pair([0, 2], values, parse),
        Some("inline-start") => Some(3),
        Some("inline-end") => Some(1),
        Some("block-start") => Some(0),
        Some("block-end") => Some(2),
        Some(name) => Some(side(name)?),
        None => None,
    };
    Sides::parse(index, values, parse)
}

pub(super) struct Dimensions {
    width: Choice<Option<Measure>>,
    height: Choice<Option<Measure>>,
    margin: [Choice<Size>; 4],
    padding: [Choice<Size>; 4],
    /// Whether the top and bottom margins of this name do not apply here.
    bare: [bool; 2],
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
            "p" | "pre" | "xmp" | "listing" | "plaintext" => Some(1.),
            "ol" | "ul" | "dir" | "menu" => {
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
            _ => super::ua::edges(name, &mut margin, &mut padding),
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
            bare: [false; 2],
        }
    }

    // Image attributes are presentational hints, so any author choice
    // wins. A fallback after the cascade would survive height:auto and
    // squash an image whose width was limited.
    pub fn hints(&mut self, attributes: &std::collections::BTreeMap<String, String>) {
        let hint = |name: &str| {
            let n = attributes.get(name)?.trim().parse::<u32>().ok()?;
            Some(Value(Some(Measure::Px(n.into()))))
        };
        self.width = hint("width").unwrap_or(self.width);
        self.height = hint("height").unwrap_or(self.height);
    }

    pub fn set_width(&mut self, value: Measure) {
        self.width = Value(Some(value));
    }

    pub fn set_height(&mut self, value: Measure) {
        self.height = Value(Some(value));
    }

    /// Drop the default top or bottom margin, also after a rollback.
    pub fn drop_margin(&mut self, sides: [bool; 2]) {
        for (side, drop) in [0, 2].into_iter().zip(sides) {
            if drop {
                self.margin[side] = Value(Size::Length(Measure::Px(0.)));
                self.bare[side / 2] = true;
            }
        }
    }

    pub fn space_after(&mut self, em: f64) {
        self.margin[2] = Value(Size::Length(Measure::Em(em)));
    }

    pub fn pad(&mut self, px: f64) {
        self.padding = [Value(Size::Length(Measure::Px(px))); 4];
    }

    /// Give spare width to the chosen horizontal sides.
    pub fn place(&mut self, before: bool, after: bool) {
        let side = |auto| {
            Value(if auto {
                Size::Auto
            } else {
                Size::Length(Measure::Px(0.))
            })
        };
        self.margin[3] = side(before);
        self.margin[1] = side(after);
    }

    pub fn resolve(
        &self,
        name: &str,
        parent: &Computed,
        rem: f64,
        sizing: BoxSizing,
        output: &mut Computed,
    ) {
        let em = output.font.size;
        let size = |value: Size| value.resolve(em, rem);
        // This unlayered author cascade rolls back to the element's UA
        // choice, which may be font-relative. Rebuild it only on demand.
        let edges =
            |choices: &[Choice<Size>; 4], parent, defaults: fn(Self) -> [Choice<Size>; 4]| {
                Edges::from([0, 1, 2, 3]).resolve(parent, |i, inherited| {
                    let choice = match choices[i] {
                        Value(Size::Revert) => {
                            let mut ua = Self::defaults(name);
                            ua.drop_margin(self.bare);
                            defaults(ua)[i]
                        }
                        value => value,
                    };
                    choice.resolve(Length::Px(0.), inherited, size)
                })
            };
        let axis = |m: Option<Measure>| m.map_or(Length::Auto, |m| length(m, em, rem));
        let model = output.geometry_mut();
        (model.lengths, model.units) = BoxLengths::split(
            sizing,
            self.width.resolve(Length::Auto, parent.width(), axis),
            self.height.resolve(Length::Auto, parent.height(), axis),
            edges(&self.margin, parent.margin(), |ua| ua.margin),
            edges(&self.padding, parent.padding(), |ua| ua.padding),
        );
    }
}

pub(super) enum DimensionProperty {
    Width(Choice<Option<Measure>>),
    Height(Choice<Option<Measure>>),
    Margin(Sides<Size>),
    Padding(Sides<Size>),
}

impl DimensionProperty {
    pub fn parse(name: &str, values: &[Token<'_>]) -> Option<Self> {
        let (name, suffix) = match name.split_once('-') {
            Some((name, edge)) => (name, Some(edge)),
            None => (name, None),
        };
        Some(match name {
            "width" if suffix.is_none() => Self::Width(Choice::parse(values, false, size)?),
            "height" if suffix.is_none() => Self::Height(Choice::parse(values, false, size)?),
            "margin" => Self::Margin(edges(suffix, values, false)?),
            "padding" => Self::Padding(edges(suffix, values, true)?),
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
