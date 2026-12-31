use super::token::{
    Token::{self, *},
    escaped, tokenize, trim,
};

use math::Channel;
use std::rc::Rc;

mod hsl;
mod math;
mod names;
mod spaces;

#[derive(Clone)]
pub(super) enum Color {
    Current,
    Rgba(u32),
    Calculated(Rc<[Channel; 4]>),
    Mixed(Rc<spaces::Mix>),
}

impl Color {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        let rgba = match tokens {
            [Hash(hex)] if hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
                let value = u32::from_str_radix(hex, 16).ok()?;
                match hex.len() {
                    3 => expand(value << 4 | 15),
                    4 => expand(value),
                    6 => value << 8 | 255,
                    8 => value,
                    _ => return None,
                }
            }
            [Function(name, args)] => {
                // Bound the secondary token buffer even for comment-heavy lists.
                if args.len() > super::calc::MAX_BYTES {
                    return None;
                }
                let tokens = tokenize(args);
                return match Model::parse(name) {
                    Some(model) => model.color(&tokens),
                    None => spaces::function(&name.to_ascii_lowercase(), &tokens),
                };
            }
            [Expanded(name, args)] => {
                let tokens = super::variables::tokens(args)?;
                return match Model::parse(name) {
                    Some(model) => model.color(&tokens),
                    None => spaces::function(&name.to_ascii_lowercase(), &tokens),
                };
            }
            [Name(name)] => match name.to_ascii_lowercase().as_str() {
                "currentcolor" => return Some(Self::Current),
                "transparent" => 0,
                "black" => 0x000000ff,
                "silver" => 0xc0c0c0ff,
                "gray" | "grey" => 0x808080ff,
                "white" => 0xffffffff,
                "maroon" => 0x800000ff,
                "red" => 0xff0000ff,
                "purple" => 0x800080ff,
                "fuchsia" | "magenta" => 0xff00ffff,
                "green" => 0x008000ff,
                "lime" => 0x00ff00ff,
                "olive" => 0x808000ff,
                "yellow" => 0xffff00ff,
                "navy" => 0x000080ff,
                "blue" => 0x0000ffff,
                "teal" => 0x008080ff,
                "aqua" | "cyan" => 0x00ffffff,
                "orange" => 0xffa500ff,
                name => names::named(name).or_else(|| names::system(name))?,
            },
            _ => return None,
        };
        Some(Self::Rgba(rgba))
    }

    pub(super) fn resolve(self, current: u32, em: f64, rem: f64) -> u32 {
        match self {
            Self::Current => current,
            Self::Rgba(value) => value,
            Self::Calculated(channels) => rgba(&channels, em, rem),
            Self::Mixed(mix) => mix.resolve(current, em, rem),
        }
    }
}

fn expand(short: u32) -> u32 {
    (0..4).fold(0, |rgba, i| {
        rgba | ((short >> (4 * i) & 15) * 17) << (8 * i)
    })
}

enum Model {
    Rgb,
    Hsl,
}

impl Model {
    fn parse(name: &str) -> Option<Self> {
        if escaped::matches(name, "rgb") || escaped::matches(name, "rgba") {
            Some(Self::Rgb)
        } else if escaped::matches(name, "hsl") || escaped::matches(name, "hsla") {
            Some(Self::Hsl)
        } else {
            None
        }
    }

    fn color(self, tokens: &[Token<'_>]) -> Option<Color> {
        let mut rest = trim(tokens);
        // A top-level comma commits the whole function to legacy syntax.
        // Keep substituted components separate even when adjacent.
        let legacy = rest.contains(&Delim(','));
        let mut components = [Invalid; 3];
        for (i, component) in components.iter_mut().enumerate() {
            if i > 0 {
                rest = if legacy {
                    trim(trim(rest).strip_prefix(&[Delim(',')])?)
                } else {
                    trim(rest.strip_prefix(&[Space])?)
                };
            }
            let (token, tail) = rest.split_first()?;
            *component = *token;
            rest = tail;
        }

        let alpha_separator = if legacy { ',' } else { '/' };
        let alpha = match trim(rest) {
            [] => Channel::number(1.),
            [Delim(separator), tail @ ..] if *separator == alpha_separator => {
                let [token] = trim(tail) else { return None };
                // HSL literals cannot retain an expression for later resolution.
                if matches!(self, Self::Hsl) && !matches!(token, Number(..)) {
                    return None;
                }
                Channel::parse(*token)?
            }
            _ => return None,
        };
        match self {
            Self::Rgb => rgb(components, alpha, legacy),
            Self::Hsl => {
                hsl::convert(components, alpha.byte(0., 0., true), legacy).map(Color::Rgba)
            }
        }
    }
}

fn rgb([r, g, b]: [Token<'_>; 3], alpha: Channel, legacy: bool) -> Option<Color> {
    let channels = [
        Channel::parse(r)?,
        Channel::parse(g)?,
        Channel::parse(b)?,
        alpha,
    ];
    if legacy
        && channels[1..3]
            .iter()
            .any(|c| c.percentage() != channels[0].percentage())
    {
        return None;
    }
    // Shared rules can match elements of different sizes. Only retain
    // expressions that depend on a font until the cascade selects it.
    Some(if channels.iter().any(Channel::needs_font) {
        Color::Calculated(Rc::new(channels))
    } else {
        Color::Rgba(rgba(&channels, 0., 0.))
    })
}

fn rgba(channels: &[Channel; 4], em: f64, rem: f64) -> u32 {
    u32::from_be_bytes(std::array::from_fn(|i| channels[i].byte(em, rem, i == 3)))
}
