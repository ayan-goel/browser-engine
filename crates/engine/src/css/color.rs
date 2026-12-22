use super::token::{
    Token::{self, *},
    escaped, tokenize, trim,
};

#[derive(Clone, Copy, Debug)]
pub(super) enum Color {
    Current,
    Rgba(u32),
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
            [Function(name, args)]
                if escaped::matches(name, "rgb") || escaped::matches(name, "rgba") =>
            {
                rgb(args)?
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
                _ => return None,
            },
            _ => return None,
        };
        Some(Self::Rgba(rgba))
    }

    pub(super) fn resolve(self, current: u32) -> u32 {
        match self {
            Self::Current => current,
            Self::Rgba(value) => value,
        }
    }
}

fn expand(short: u32) -> u32 {
    (0..4).fold(0, |rgba, i| {
        rgba | ((short >> (4 * i) & 15) * 17) << (8 * i)
    })
}

fn rgb(args: &str) -> Option<u32> {
    // Bound the secondary token buffer even for malformed or comment-heavy
    // arguments. Refuse the declaration before allocating for either syntax.
    if args.len() > 1024 {
        return None;
    }
    let tokens = tokenize(args);
    let mut rest = trim(&tokens);
    // A comma anywhere commits the whole function to legacy syntax.
    // Mixing separators or channel units there must never partially apply.
    let legacy = rest.contains(&Delim(','));
    let mut unit = None;
    let mut rgb = 0;
    for i in 0..3 {
        if i > 0 {
            rest = if legacy {
                trim(trim(rest).strip_prefix(&[Delim(',')])?)
            } else {
                trim(rest.strip_prefix(&[Space])?)
            };
        }
        let [Number(n, u @ ("" | "%")), tail @ ..] = rest else {
            return None;
        };
        if legacy && unit.replace(u).is_some_and(|prev| prev != u) {
            return None;
        }
        let byte = if *u == "%" {
            percentage(*n)
        } else {
            n.clamp(0., 255.)
        };
        rgb = rgb << 8 | byte.round() as u32;
        rest = tail;
    }

    let alpha_separator = if legacy { ',' } else { '/' };
    let alpha = match trim(rest) {
        [] => 255,
        [Delim(separator), tail @ ..] if *separator == alpha_separator => match trim(tail) {
            [Number(n, "")] => (n.clamp(0., 1.) * 255.).round() as u32,
            [Number(n, "%")] => percentage(*n).round() as u32,
            _ => return None,
        },
        _ => return None,
    };
    Some(rgb << 8 | alpha)
}

fn percentage(n: f64) -> f64 {
    // Clamp before scaling to prevent overflow. Keep half-byte ties intact
    // until the final rounding into the engine's RGBA8 representation.
    n.clamp(0., 100.) * 255. / 100.
}
