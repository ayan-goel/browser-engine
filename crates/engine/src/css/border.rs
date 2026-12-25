use super::{
    Computed,
    color::Color,
    declaration::Choice::{self, *},
    edges::{Edges, Sides, side},
    token::Token::{self, *},
    units::Measure,
};

mod colors;
use colors::Palette;

pub(super) struct Border {
    width: [Choice<Measure>; 4],
    solid: [Choice<bool>; 4],
    color: Palette,
}

impl Border {
    pub fn solid(width: f64, color: Color) -> Self {
        Self {
            width: [Value(Measure::Px(width)); 4],
            solid: [Value(true); 4],
            color: Palette::Shared(Value(color)),
        }
    }

    /// No border, but a color for one that sets only a style or width.
    pub fn tinted(color: Color) -> Self {
        Self {
            color: Palette::Shared(Value(color)),
            ..Self::initial()
        }
    }

    pub fn control(disabled: bool) -> Self {
        Self {
            width: [Value(Measure::Px(1.)); 4],
            solid: [Value(true); 4],
            color: Palette::Shared(Value(Color::Rgba(if disabled {
                0xa0abb5ff
            } else {
                0x5a646eff
            }))),
        }
    }

    pub fn initial() -> Self {
        Self {
            width: [Initial; 4],
            solid: [Initial; 4],
            color: Palette::Shared(Initial),
        }
    }

    pub fn resolve(
        self,
        parent: &Computed,
        solid: Edges<bool>,
        rem: f64,
        output: &mut Computed,
    ) -> (Edges<bool>, Option<Edges<u32>>) {
        let em = output.font.size;
        let solid = Edges::from(self.solid).resolve(solid, |v, p| v.resolve(false, p, |v| v));
        let widths = Edges::from(self.width).resolve(parent.border_width, |v, p| {
            v.resolve(3., p, |m| m.pixels(em, rem))
        });
        // Border style suppresses the computed width. Keep the style itself
        // so an inherited solid border can still override a zero width.
        output.border_width = widths.resolve(solid, |w, show| if show { w } else { 0. });
        let colors = self.color.resolve(parent, output, rem);
        output.border_color = colors.top;
        (solid, (colors != Edges::all(colors.top)).then_some(colors))
    }
}

fn width(tokens: &[Token<'_>]) -> Option<Measure> {
    if let [Name(keyword)] = tokens {
        return match keyword.to_ascii_lowercase().as_str() {
            "medium" => Some(Measure::Px(3.)),
            "thin" => Some(Measure::Px(1.)),
            "thick" => Some(Measure::Px(5.)),
            _ => None,
        };
    }
    match Measure::nonnegative(tokens)? {
        Measure::Percent(_) => None,
        value => Some(value),
    }
}

fn style(tokens: &[Token<'_>]) -> Option<bool> {
    match tokens {
        [Name(s)] if s.eq_ignore_ascii_case("solid") => Some(true),
        [Name(s)] if s.eq_ignore_ascii_case("none") => Some(false),
        _ => None,
    }
}

pub(super) struct Shorthand {
    width: Measure,
    solid: bool,
    color: Color,
}

fn shorthand(tokens: &[Token<'_>]) -> Option<Shorthand> {
    if tokens.is_empty() {
        return None;
    }
    let (mut size, mut solid, mut color) = (None, None, None);
    for part in tokens.split(|t| *t == Space).filter(|v| !v.is_empty()) {
        if let Some(v) = width(part) {
            if size.replace(v).is_some() {
                return None;
            }
        } else if let Some(v) = style(part) {
            if solid.replace(v).is_some() {
                return None;
            }
        } else if color.replace(Color::parse(part)?).is_some() {
            return None;
        }
    }
    Some(Shorthand {
        width: size.unwrap_or(Measure::Px(3.)),
        solid: solid.unwrap_or(false),
        color: color.unwrap_or(Color::Current),
    })
}

pub(super) enum BorderProperty {
    Width(Sides<Measure>),
    Style(Sides<bool>),
    Colors(Palette),
    OneColor(usize, Choice<Color>),
    One(usize, Choice<Shorthand>),
    All(Choice<Shorthand>),
}

impl BorderProperty {
    pub fn parse(name: &str, values: &[Token<'_>]) -> Option<Self> {
        if name == "border" {
            return Some(Self::All(Choice::parse(values, false, shorthand)?));
        }
        let suffix = name.strip_prefix("border-")?;
        if let Some(i) = side(suffix) {
            return Some(Self::One(i, Choice::parse(values, false, shorthand)?));
        }
        let (edge, field) = match suffix.split_once('-') {
            Some((edge, field)) => (Some(side(edge)?), field),
            None => (None, suffix),
        };
        Some(match field {
            "width" => Self::Width(Sides::parse(edge, values, width)?),
            "style" => Self::Style(Sides::parse(edge, values, style)?),
            "color" => match edge {
                Some(i) => Self::OneColor(i, Choice::parse(values, false, Color::parse)?),
                None => Self::Colors(Palette::parse(values)?),
            },
            _ => return None,
        })
    }

    pub fn apply(&self, border: &mut Border) {
        match self {
            Self::Width(v) => v.apply(&mut border.width),
            Self::Style(v) => v.apply(&mut border.solid),
            Self::Colors(v) => border.color = v.clone(),
            Self::OneColor(i, v) => border.color.set(*i, v.clone()),
            Self::All(v) | Self::One(_, v) => {
                let (width, solid, color) = match v {
                    Initial => (Initial, Initial, Initial),
                    Inherit => (Inherit, Inherit, Inherit),
                    Value(s) => (Value(s.width), Value(s.solid), Value(s.color.clone())),
                };
                if let Self::One(i, _) = self {
                    border.width[*i] = width;
                    border.solid[*i] = solid;
                    border.color.set(*i, color);
                } else {
                    border.width = [width; 4];
                    border.solid = [solid; 4];
                    border.color = Palette::Shared(color);
                }
            }
        }
    }
}
