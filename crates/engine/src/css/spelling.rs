//! Other spellings of what this engine already does. Older prefixes, single
//! axes and richer keywords become the nearest form the properties read, so
//! a page loses a nuance and not the whole declaration.
mod movement;
use super::token::Token::{self, *};
use movement::movement;

type Values<'a> = Vec<Token<'a>>;

/// The canonical name and value, or none if the pair is already canonical.
pub(super) fn canonical<'a>(name: &str, values: &[Token<'a>]) -> Option<(String, Values<'a>)> {
    let plain = unprefixed(name);
    let renamed = plain.unwrap_or(name);
    let (target, value) = match renamed {
        "-webkit-text-fill-color" => ("color", None),
        "overflow-x" | "overflow-y" => ("overflow", None),
        "overflow" if values.len() > 1 => ("overflow", first(values)),
        "border-style"
        | "border-top-style"
        | "border-right-style"
        | "border-bottom-style"
        | "border-left-style" => (renamed, lines(values)),
        "border" | "border-top" | "border-right" | "border-bottom" | "border-left" => {
            (renamed, lines(values))
        }
        "border-inline-start" | "border-inline-end" | "border-block-start" | "border-block-end" => {
            let side = physical(&renamed["border-".len()..]);
            return Some((
                format!("border-{side}"),
                lines(values).unwrap_or(values.into()),
            ));
        }
        name if name.starts_with("border-inline-") || name.starts_with("border-block-") => {
            let rest = &name["border-".len()..];
            let (axis, field) = rest.rsplit_once('-')?;
            let side = physical(axis);
            if side == axis {
                return None;
            }
            let values = lines(values).unwrap_or(values.into());
            return Some((format!("border-{side}-{field}"), values));
        }
        "border-radius" => (renamed, corners(values)),
        "border-top-left-radius" | "border-start-start-radius" => ("border-radius", None),
        "word-break" => ("overflow-wrap", breaking(values)),
        "text-wrap" | "text-wrap-mode" => ("white-space", wrapping(values)),
        "text-align" => (renamed, alignment(values)),
        "display" => (renamed, boxes(values)),
        "position" => (renamed, one(values, &[("-webkit-sticky", "sticky")])),
        "transform" => return movement(values),
        "visibility" => (renamed, one(values, &[("collapse", "hidden")])),
        "font-weight" => (
            renamed,
            one(values, &[("bolder", "bold"), ("lighter", "normal")]),
        ),
        "font-style" if matches!(values.first(), Some(Name(s)) if s.eq_ignore_ascii_case("oblique")) => {
            (renamed, Some(vec![Name("italic")]))
        }
        // Both are how pages keep text for screen readers alone. Any other
        // shape would cut a box, which this engine leaves whole.
        "clip" | "clip-path" if vanishes(values) => ("visibility", Some(vec![Name("hidden")])),
        _ => (renamed, None),
    };
    if value.is_none() && target == name {
        return None;
    }
    Some((target.into(), value.unwrap_or(values.into())))
}

fn unprefixed(name: &str) -> Option<&str> {
    let bare = name
        .strip_prefix("-webkit-")
        .or_else(|| name.strip_prefix("-moz-"))
        .or_else(|| name.strip_prefix("-ms-"))?;
    let known = bare.starts_with("flex")
        || bare.starts_with("align-")
        || bare.starts_with("justify-")
        || bare.starts_with("mask")
        || matches!(
            bare,
            "box-sizing"
                | "transform"
                | "border-radius"
                | "box-shadow"
                | "order"
                | "background-size"
                | "line-clamp"
                | "background-clip"
                | "background-origin"
                | "clip-path"
                | "opacity"
        );
    known.then_some(bare)
}

fn physical(axis: &str) -> &str {
    match axis {
        "inline-start" => "left",
        "inline-end" => "right",
        "block-start" => "top",
        "block-end" => "bottom",
        other => other,
    }
}

/// Replace one keyword that is the whole value.
fn one<'a>(values: &[Token<'a>], names: &[(&str, &'static str)]) -> Option<Values<'a>> {
    let [Name(word)] = values else { return None };
    names
        .iter()
        .find(|(from, _)| word.eq_ignore_ascii_case(from))
        .map(|(_, to)| vec![Name(to)])
}

fn first<'a>(values: &[Token<'a>]) -> Option<Values<'a>> {
    // A box clips both of its axes or neither, so the stricter one decides.
    let words = values.iter().filter(|t| **t != Space);
    let known = ["visible", "hidden", "clip", "scroll", "auto"];
    let known =
        |t: &Token<'_>| matches!(t, Name(s) if known.iter().any(|k| s.eq_ignore_ascii_case(k)));
    if words.clone().count() != 2 || !words.clone().all(known) {
        return None;
    }
    let hidden = values
        .iter()
        .find(|t| matches!(t, Name(s) if !s.eq_ignore_ascii_case("visible")));
    hidden.or(values.first()).map(|token| vec![*token])
}

/// Every drawn line is solid here.
fn lines<'a>(values: &[Token<'a>]) -> Option<Values<'a>> {
    let mut changed = false;
    let values = values
        .iter()
        .map(|token| match token {
            Name(s)
                if [
                    "dotted", "dashed", "double", "groove", "ridge", "inset", "outset",
                ]
                .iter()
                .any(|n| s.eq_ignore_ascii_case(n)) =>
            {
                changed = true;
                Name("solid")
            }
            Name(s) if s.eq_ignore_ascii_case("hidden") => {
                changed = true;
                Name("none")
            }
            token => *token,
        })
        .collect();
    changed.then_some(values)
}

/// One curve serves all four corners. A box with a square corner stays
/// square, since rounding it would detach it from what it touches.
fn corners<'a>(values: &[Token<'a>]) -> Option<Values<'a>> {
    let axis: Vec<_> = values
        .split(|t| *t == Delim('/'))
        .next()?
        .iter()
        .filter(|t| **t != Space)
        .collect();
    if axis.len() < 2 {
        return None;
    }
    let least = axis.iter().min_by(|a, b| {
        let size = |t: &Token<'_>| match t {
            Number(n, _) => *n,
            _ => f64::MAX,
        };
        size(a).total_cmp(&size(b))
    })?;
    Some(vec![**least])
}

/// Whether a clipping shape leaves nothing to see.
fn vanishes(values: &[Token<'_>]) -> bool {
    let [Function(name, body)] = values else {
        return false;
    };
    let tokens = super::token::tokenize(body);
    let sides: Vec<_> = tokens
        .iter()
        .filter_map(|t| match t {
            Number(n, unit) => Some((*n, *unit)),
            _ => None,
        })
        .collect();
    match name.to_ascii_lowercase().as_str() {
        // Offsets from the top left corner, so small ones leave a dot.
        "rect" => sides.len() == 4 && sides.iter().all(|(n, _)| *n <= 1.),
        "inset" => sides
            .iter()
            .any(|(n, unit)| *unit == "%" && (*n >= 99. || sides.len() == 1 && *n >= 50.)),
        "circle" => matches!(sides.first(), Some((n, _)) if *n == 0.),
        _ => false,
    }
}

fn breaking<'a>(values: &[Token<'a>]) -> Option<Values<'a>> {
    one(
        values,
        &[
            ("break-all", "anywhere"),
            ("break-word", "anywhere"),
            ("keep-all", "normal"),
        ],
    )
}

fn wrapping<'a>(values: &[Token<'a>]) -> Option<Values<'a>> {
    one(
        values,
        &[
            ("wrap", "normal"),
            ("balance", "normal"),
            ("pretty", "normal"),
            ("stable", "normal"),
        ],
    )
}

fn alignment<'a>(values: &[Token<'a>]) -> Option<Values<'a>> {
    one(
        values,
        &[
            // Lines keep their natural spaces.
            ("justify", "start"),
            ("justify-all", "start"),
            ("match-parent", "inherit"),
            ("-webkit-center", "center"),
            ("-webkit-left", "left"),
            ("-webkit-right", "right"),
            ("-webkit-match-parent", "inherit"),
        ],
    )
}

fn boxes<'a>(values: &[Token<'a>]) -> Option<Values<'a>> {
    one(
        values,
        &[
            ("-webkit-flex", "flex"),
            ("-ms-flexbox", "flex"),
            ("-webkit-inline-flex", "inline-flex"),
            // Pages use the old box to clamp lines of ordinary text.
            ("-webkit-box", "flow-root"),
            ("-webkit-inline-box", "inline-block"),
        ],
    )
}
