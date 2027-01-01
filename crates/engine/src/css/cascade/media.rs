//! Conditions of at-rules. A page is drawn once on a color screen without
//! motion or scripts, so most features have a fixed answer.
mod range;
use crate::css::{
    calc::Sum,
    token::{
        Token::{self, *},
        tokenize, trim,
    },
    typography::INITIAL_SIZE,
    units::Measure,
};
use range::range;
use std::cmp::Ordering;

/// Nested groups and at-rules, independently.
pub(super) const MAX_DEPTH: usize = 8;

/// The window in CSS pixels. Without a height, a query about it fails.
#[derive(Clone, Copy, Debug)]
pub(in crate::css) struct View {
    pub width: f64,
    pub height: Option<f64>,
}

impl View {
    pub fn valid(self) -> Option<Self> {
        let usable = |n: f64| n.is_finite() && n >= 0.;
        (usable(self.width) && self.height.is_none_or(usable)).then_some(self)
    }
}

/// An unknown feature is neither true nor false. Negating it must not turn
/// a condition this engine cannot judge into a match.
type Answer = Option<bool>;

pub(in crate::css) fn matches(query: &[Token<'_>], view: View) -> bool {
    trim(query).is_empty()
        || query
            .split(|t| *t == Delim(','))
            .any(|arm| choice(trim(arm), view) == Some(true))
}

fn word(token: &Token<'_>, expected: &str) -> bool {
    matches!(token, Name(s) if s.eq_ignore_ascii_case(expected))
}

fn choice(tokens: &[Token<'_>], view: View) -> Answer {
    let (negate, rest) = match tokens {
        [first, rest @ ..] if word(first, "not") => (true, trim(rest)),
        [first, rest @ ..] if word(first, "only") => (false, trim(rest)),
        _ => (false, tokens),
    };
    let [Name(kind), rest @ ..] = rest else {
        // Without a media type the whole arm is one condition.
        return condition(tokens, 0, &|body| feature(body, view));
    };
    let mut answer = match kind.to_ascii_lowercase().as_str() {
        "all" | "screen" => Some(true),
        "and" | "or" | "not" | "layer" => return None,
        _ => Some(false),
    };
    match trim(rest) {
        [] => {}
        [and, rest @ ..] if word(and, "and") => {
            let more = condition(trim(rest), 0, &|body| feature(body, view));
            answer = both(answer, more);
        }
        _ => return None,
    }
    if negate { answer.map(|v| !v) } else { answer }
}

fn both(a: Answer, b: Answer) -> Answer {
    match (a, b) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    }
}

/// Groups joined by one kind of operator, as media and support queries share.
/// Only a group that is not itself a condition reaches `leaf`.
pub(super) fn condition(
    tokens: &[Token<'_>],
    depth: usize,
    leaf: &dyn Fn(&[Token<'_>]) -> Answer,
) -> Answer {
    if depth > MAX_DEPTH {
        return None;
    }
    if let [first, rest @ ..] = tokens
        && word(first, "not")
    {
        return condition(trim(rest), depth + 1, leaf).map(|v| !v);
    }
    let group = |token: &Token<'_>| match token {
        Group(body) => {
            let inner = tokenize(body);
            let inner = trim(&inner);
            let nested = matches!(inner, [Group(_) | Function(..), ..])
                || matches!(inner, [first, ..] if word(first, "not"));
            if nested {
                condition(inner, depth + 1, leaf)
            } else {
                leaf(inner)
            }
        }
        Function(..) => leaf(std::slice::from_ref(token)),
        _ => None,
    };
    let [first, rest @ ..] = tokens else {
        return None;
    };
    let mut answer = group(first);
    let mut rest = trim(rest);
    let mut operator = None;
    while let [join, tail @ ..] = rest {
        let either = word(join, "or");
        // Mixing the two without parentheses has no defined meaning.
        if !either && !word(join, "and") || operator.is_some_and(|kind| kind != either) {
            return None;
        }
        operator = Some(either);
        let [next, tail @ ..] = trim(tail) else {
            return None;
        };
        let next = group(next);
        answer = if either {
            both(answer.map(|v| !v), next.map(|v| !v)).map(|v| !v)
        } else {
            both(answer, next)
        };
        rest = trim(tail);
    }
    answer
}

fn feature(tokens: &[Token<'_>], view: View) -> Answer {
    match tokens {
        [Name(name)] => present(&name.to_ascii_lowercase(), view),
        [Name(name), rest @ ..] if matches!(trim(rest), [Delim(':'), ..]) => {
            plain(&name.to_ascii_lowercase(), trim(&trim(rest)[1..]), view)
        }
        _ => range(tokens, view),
    }
}

fn present(name: &str, view: View) -> Answer {
    match name {
        "width" => Some(view.width > 0.),
        "height" => view.height.map(|h| h > 0.),
        "color"
        | "hover"
        | "any-hover"
        | "pointer"
        | "any-pointer"
        | "aspect-ratio"
        | "resolution"
        | "prefers-reduced-motion" => Some(true),
        "monochrome"
        | "grid"
        | "color-index"
        | "scripting"
        | "inverted-colors"
        | "forced-colors"
        | "prefers-contrast"
        | "prefers-reduced-transparency" => Some(false),
        _ => None,
    }
}

fn plain(name: &str, value: &[Token<'_>], view: View) -> Answer {
    let (bound, base) = match name.split_once('-') {
        Some(("min", base)) => (Some(Ordering::Greater), base),
        Some(("max", base)) => (Some(Ordering::Less), base),
        _ => (None, name),
    };
    if let Some(actual) = measure(base, view) {
        let order = actual?.partial_cmp(&quantity(base, value)?)?;
        return Some(order == Ordering::Equal || Some(order) == bound);
    }
    let [Name(value)] = value else {
        return match (name, value) {
            ("grid" | "monochrome" | "-webkit-transform-3d", [Number(n, "")]) => Some(*n == 0.),
            ("min-color" | "color", [Number(n, "")]) => Some(*n <= 8.),
            _ => None,
        };
    };
    let value = value.to_ascii_lowercase();
    let is = |expected: &str| Some(value == expected);
    match name {
        "orientation" => {
            let portrait = view.height? >= view.width;
            Some((value == "portrait") == portrait)
        }
        "prefers-color-scheme" => is("light"),
        // The engine draws no animation, so this states a fact. Pages then
        // show at once what they would otherwise fade in.
        "prefers-reduced-motion" => is("reduce"),
        "hover" | "any-hover" => is("hover"),
        "pointer" | "any-pointer" => is("fine"),
        "scripting" | "forced-colors" | "inverted-colors" => is("none"),
        "prefers-contrast" | "prefers-reduced-data" | "prefers-reduced-transparency" => {
            is("no-preference")
        }
        "display-mode" => is("browser"),
        "color-gamut" => is("srgb"),
        "dynamic-range" | "video-dynamic-range" => is("standard"),
        "update" => is("none"),
        "overflow-block" | "overflow-inline" => is("scroll"),
        "scan" => is("progressive"),
        _ => None,
    }
}

/// The current value of a feature with a size, or none for other features.
/// The inner option is empty when the caller did not say how tall it is.
fn measure(name: &str, view: View) -> Option<Option<f64>> {
    match name {
        "width" | "device-width" | "inline-size" => Some(Some(view.width)),
        "height" | "device-height" | "block-size" => Some(view.height),
        "aspect-ratio" | "device-aspect-ratio" => Some(view.height.map(|h| view.width / h)),
        // A pinned density keeps one page's image choice at every scale.
        "resolution"
        | "-webkit-device-pixel-ratio"
        | "webkit-min-device-pixel-ratio"
        | "webkit-max-device-pixel-ratio" => Some(Some(1.)),
        _ => None,
    }
}

fn quantity(name: &str, value: &[Token<'_>]) -> Option<f64> {
    match value {
        [Number(n, "")] if name.ends_with("ratio") => Some(*n),
        [Number(a, ""), rest @ ..] if name.ends_with("aspect-ratio") => match trim(rest) {
            [Delim('/'), rest @ ..] => match trim(rest) {
                [Number(b, "")] if *b > 0. => Some(a / b),
                _ => None,
            },
            _ => None,
        },
        [Number(n, unit)] if name == "resolution" => match unit.to_ascii_lowercase().as_str() {
            "dppx" | "x" => Some(*n),
            "dpi" => Some(n / 96.),
            "dpcm" => Some(n * 2.54 / 96.),
            _ => None,
        },
        [Function(name, body)] if name.eq_ignore_ascii_case("calc") => {
            let (px, percent) = Sum::parse(body)?.coefficients(INITIAL_SIZE, INITIAL_SIZE);
            (percent == 0.).then_some(px)
        }
        // Author sizes are unknown until the cascade runs, so both relative
        // units use the initial font.
        [token] => match Measure::parse(*token)? {
            Measure::Px(px) => Some(px),
            Measure::Em(n) | Measure::Rem(n) => Some(n * INITIAL_SIZE),
            _ => None,
        },
        _ => None,
    }
    .filter(|n| n.is_finite())
}
