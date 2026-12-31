//! Two colors mixed in a given space.
use super::*;

pub(super) fn mix(tokens: &[Token<'_>]) -> Option<Color> {
    let mut args = tokens.split(|t| *t == Delim(','));
    let (Some(method), Some(a), Some(b), None) =
        (args.next(), args.next(), args.next(), args.next())
    else {
        return None;
    };
    let method: Vec<_> = trim(method).iter().filter(|t| **t != Space).collect();
    let [Name(word), Name(space), ..] = method[..] else {
        return None;
    };
    if !word.eq_ignore_ascii_case("in") {
        return None;
    }
    let side = |tokens: &[Token<'_>]| {
        let mut share = None;
        let mut color = None;
        for token in trim(tokens).iter().filter(|t| **t != Space) {
            match token {
                Number(n, "%") if share.is_none() => share = Some(n / 100.),
                token => color = Some(Color::parse(std::slice::from_ref(token))?),
            }
        }
        Some((color?, share))
    };
    let ((a, p), (b, q)) = (side(a)?, side(b)?);
    let (p, q) = match (p, q) {
        (None, None) => (0.5, 0.5),
        (Some(p), None) => (p, 1. - p),
        (None, Some(q)) => (1. - q, q),
        (Some(p), Some(q)) => (p, q),
    };
    if !(p + q > 0. && p >= 0. && q >= 0.) {
        return None;
    }
    let mixed = Mix {
        sides: (a, b),
        share: q / (p + q),
        fade: (p + q).min(1.),
        // Every other space is close enough to the even one for a tint.
        even: !space.eq_ignore_ascii_case("srgb"),
    };
    Some(Color::Mixed(Rc::new(mixed)))
}

/// Kept until the element's own color is known.
pub(in crate::css) struct Mix {
    sides: (Color, Color),
    /// How much of the second color there is.
    share: f64,
    fade: f64,
    even: bool,
}

impl Mix {
    pub(in crate::css) fn resolve(&self, current: u32, em: f64, rem: f64) -> u32 {
        let (a, b) = &self.sides;
        let a = a.clone().resolve(current, em, rem);
        let b = b.clone().resolve(current, em, rem);
        let alpha = |rgba: u32| f64::from(rgba & 255) / 255.;
        let (wa, wb) = (alpha(a) * (1. - self.share), alpha(b) * self.share);
        let total = wa + wb;
        if total <= 0. {
            return 0;
        }
        // Premultiplied, so mixing with a transparent color only fades.
        let blend = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|i| (a[i] * wa + b[i] * wb) / total);
        let rgb = if self.even {
            from_oklab(blend(to_oklab(a), to_oklab(b)))
        } else {
            let channels = |rgba: u32| {
                let [r, g, b, _] = rgba.to_be_bytes().map(|v| f64::from(v) / 255.);
                [r, g, b]
            };
            blend(channels(a), channels(b))
        };
        pack(rgb, total * self.fade)
    }
}
