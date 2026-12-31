//! Perceptual and wide color spaces, brought into sRGB where the engine
//! paints. A color outside it is clipped to the nearest channel values.
mod mix;
use super::{Color, Token, trim};
use crate::css::token::Token::*;
pub(in crate::css) use mix::Mix;
use mix::mix;
use std::rc::Rc;

/// A channel, where a percentage counts as a share of `whole`.
fn channel(token: &Token<'_>, whole: f64) -> Option<f64> {
    match token {
        Number(n, "") => Some(*n),
        Number(n, "%") => Some(n / 100. * whole),
        Name(s) if s.eq_ignore_ascii_case("none") => Some(0.),
        _ => None,
    }
}

fn angle(token: &Token<'_>) -> Option<f64> {
    let Number(n, unit) = token else {
        return channel(token, 0.);
    };
    let turn = match unit.to_ascii_lowercase().as_str() {
        "" | "deg" => 360.,
        "grad" => 400.,
        "rad" => std::f64::consts::TAU,
        "turn" => 1.,
        _ => return None,
    };
    Some(n / turn * std::f64::consts::TAU)
}

/// Three channels and an optional alpha after a slash.
fn parts<'s, 'a>(tokens: &'s [Token<'a>]) -> Option<([&'s Token<'a>; 3], f64)> {
    let mut halves = trim(tokens).split(|t| *t == Delim('/'));
    let channels: Vec<_> = halves.next()?.iter().filter(|t| **t != Space).collect();
    let alpha = match halves.next() {
        None => 1.,
        Some(rest) => match trim(rest) {
            [token] => channel(token, 1.)?.clamp(0., 1.),
            _ => return None,
        },
    };
    (halves.next().is_none()).then_some((channels.try_into().ok()?, alpha))
}

fn encode(linear: f64) -> f64 {
    let v = linear.abs();
    let v = if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1. / 2.4) - 0.055
    };
    v.copysign(linear)
}

fn decode(encoded: f64) -> f64 {
    if encoded <= 0.040_45 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

fn pack(rgb: [f64; 3], alpha: f64) -> u32 {
    let byte = |v: f64| (v.clamp(0., 1.) * 255.).round() as u8;
    u32::from_be_bytes([byte(rgb[0]), byte(rgb[1]), byte(rgb[2]), byte(alpha)])
}

fn from_oklab([l, a, b]: [f64; 3]) -> [f64; 3] {
    let x = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let y = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let z = (l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    [
        4.076_741_662_1 * x - 3.307_711_591_3 * y + 0.230_969_929_2 * z,
        -1.268_438_004_6 * x + 2.609_757_401_1 * y - 0.341_319_396_5 * z,
        -0.004_196_086_3 * x - 0.703_418_614_7 * y + 1.707_614_701 * z,
    ]
    .map(encode)
}

fn to_oklab(rgba: u32) -> [f64; 3] {
    let [r, g, b, _] = rgba.to_be_bytes().map(|v| decode(f64::from(v) / 255.));
    let x = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let y = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let z = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * x + 0.793_617_785 * y - 0.004_072_046_8 * z,
        1.977_998_495_1 * x - 2.428_592_205 * y + 0.450_593_709_9 * z,
        0.025_904_037_1 * x + 0.782_771_766_2 * y - 0.808_675_766 * z,
    ]
}

fn from_lab([l, a, b]: [f64; 3]) -> [f64; 3] {
    let y = (l + 16.) / 116.;
    let unfold = |t: f64| {
        if t > 6. / 29. {
            t.powi(3)
        } else {
            3. * (6. / 29_f64).powi(2) * (t - 4. / 29.)
        }
    };
    // D50 white, then adapted to sRGB's D65 in one matrix.
    let x = 0.964_22 * unfold(y + a / 500.);
    let z = 0.825_21 * unfold(y - b / 200.);
    let y = unfold(y);
    [
        3.133_856_1 * x - 1.616_866_7 * y - 0.490_614_6 * z,
        -0.978_768_4 * x + 1.916_141_5 * y + 0.033_454 * z,
        0.071_945_3 * x - 0.228_991_4 * y + 1.405_242_7 * z,
    ]
    .map(encode)
}

pub(super) fn function(name: &str, tokens: &[Token<'_>]) -> Option<Color> {
    let polar = |[l, c, h]: [f64; 3]| [l, c * h.cos(), c * h.sin()];
    let rgb = |rgb, alpha| Some(Color::Rgba(pack(rgb, alpha)));
    match name {
        "oklab" | "oklch" | "lab" | "lch" => {
            let ([l, a, b], alpha) = parts(tokens)?;
            let ok = name.starts_with("ok");
            let (white, chroma) = if ok { (1., 0.4) } else { (100., 150.) };
            let light = channel(l, white)?.clamp(0., white);
            let lab = if name.ends_with("ch") {
                polar([light, channel(a, chroma)?.max(0.), angle(b)?])
            } else {
                let whole = if ok { 0.4 } else { 125. };
                [light, channel(a, whole)?, channel(b, whole)?]
            };
            rgb(if ok { from_oklab(lab) } else { from_lab(lab) }, alpha)
        }
        "hwb" => {
            let ([h, w, b], alpha) = parts(tokens)?;
            let (white, black) = (channel(w, 1.)?, channel(b, 1.)?);
            let share = |v: f64, t: &Token<'_>| {
                if matches!(t, Number(_, "%")) {
                    v
                } else {
                    v / 100.
                }
            };
            let (white, black) = (share(white, w), share(black, b));
            let sum = (white + black).max(1.);
            let (white, black) = (white / sum, black / sum);
            let hue = angle(h)?.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * 6.;
            let pure = |shift: f64| {
                let k = (hue + shift).rem_euclid(6.);
                ((k - 3.).abs() - 1.).clamp(0., 1.)
            };
            let mix = |v: f64| v * (1. - white - black) + white;
            rgb([mix(pure(0.)), mix(pure(4.)), mix(pure(2.))], alpha)
        }
        "color" => {
            let [Name(space), rest @ ..] = trim(tokens) else {
                return None;
            };
            let ([a, b, c], alpha) = parts(rest)?;
            let v = [channel(a, 1.)?, channel(b, 1.)?, channel(c, 1.)?];
            match space.to_ascii_lowercase().as_str() {
                "srgb" => rgb(v, alpha),
                "srgb-linear" => rgb(v.map(encode), alpha),
                "display-p3" => {
                    let [r, g, b] = v.map(decode);
                    let linear = [
                        1.224_940_2 * r - 0.224_940_2 * g,
                        -0.042_056_9 * r + 1.042_056_9 * g,
                        -0.019_637_6 * r - 0.078_636 * g + 1.098_273_6 * b,
                    ];
                    rgb(linear.map(encode), alpha)
                }
                _ => None,
            }
        }
        // The engine draws every page in its light scheme.
        "light-dark" => {
            let mut sides = tokens.split(|t| *t == Delim(','));
            let light = Color::parse(trim(sides.next()?))?;
            Color::parse(trim(sides.next()?))?;
            sides.next().is_none().then_some(light)
        }
        "color-mix" => mix(tokens),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css::token::tokenize;

    fn color(source: &str) -> Option<u32> {
        Color::parse(&tokenize(source)).map(|c| c.resolve(0x112233ff, 16., 16.))
    }

    #[test]
    fn spaces_agree_with_the_reference_browser() {
        for (source, expected) in [
            ("oklch(0.7 0.15 150)", 0x4cb86aff),
            ("oklch(62.8% 0.2577 29.23)", 0xff0000ff),
            ("oklab(1 0 0 / 50%)", 0xffffff80),
            ("lab(50% 40 59.5)", 0xbf5700ff),
            ("lch(29.2345% 44.2 27)", 0x7d2329ff),
            ("hwb(120 0% 50%)", 0x008000ff),
            ("hwb(0 100% 100%)", 0x808080ff),
            ("color(srgb 1 0.5 0)", 0xff8000ff),
            ("color(display-p3 1 1 1)", 0xffffffff),
            ("color-mix(in oklab, red, blue)", 0x8c53a2ff),
            ("color-mix(in oklab, white 30%, green)", 0x64a65eff),
            ("color(display-p3 0.5 0.7 0.2)", 0x70b400ff),
            ("light-dark(#fff, #000)", 0xffffffff),
            ("color-mix(in srgb, red, blue)", 0x800080ff),
            (
                "color-mix(in srgb, currentcolor 25%, transparent)",
                0x11223340,
            ),
            ("color-mix(in srgb, white 20%, black 20%)", 0x80808066),
            ("RebeccaPurple", 0x663399ff),
            ("CanvasText", 0x000000ff),
        ] {
            let actual = color(source).unwrap_or_else(|| panic!("{source}"));
            let near = actual
                .to_be_bytes()
                .iter()
                .zip(u32::to_be_bytes(expected))
                .all(|(a, b)| a.abs_diff(b) <= 1);
            assert!(near, "{source} {actual:08x} {expected:08x}");
        }
        for source in [
            "oklch(1 2)",
            "color(x 1 1 1)",
            "color-mix(red, blue)",
            "hwb(1 2 3 4)",
        ] {
            assert_eq!(color(source), None, "{source}");
        }
    }
}
