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
    let values = tokenize(args);
    let mut channels = values.split(|v| *v == Delim(',')).map(trim);
    let mut rgb = 0;
    let mut unit = None;
    for _ in 0..3 {
        let [Number(n, u @ ("" | "%"))] = channels.next()? else {
            return None;
        };
        if unit.replace(u).is_some_and(|prev| prev != u) {
            return None;
        }
        let byte = if *u == "%" { n / 100. * 255. } else { *n };
        rgb = rgb << 8 | byte.clamp(0., 255.).round() as u32;
    }
    let alpha = match channels.next() {
        None => 1.,
        Some([Number(n, "")]) => *n,
        Some([Number(n, "%")]) => n / 100.,
        _ => return None,
    };
    channels
        .next()
        .is_none()
        .then_some(rgb << 8 | (alpha.clamp(0., 1.) * 255.).round() as u32)
}
