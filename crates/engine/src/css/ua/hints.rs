//! Legacy table attributes as presentational hints. The HTML Standard places
//! them below every author rule, which is where the UA slots already are.
use super::*;
use crate::css::{Float, Sides, WhiteSpace, table_model::Spacing};

// Far beyond any page, and small enough that sums of sizes stay exact.
const MAX: f64 = 16_777_216.;

pub(super) fn apply(
    doc: &Document,
    owner: Option<NodeId>,
    name: &str,
    attributes: &Attributes,
    style: &mut Specified,
) {
    let cell = matches!(name, "td" | "th");
    if cell && let Some(table) = table_of(doc, owner) {
        from_table(table, style);
    }
    if attributes.is_empty() {
        return;
    }
    let get = |key: &str| attributes.get(key).map(String::as_str);
    let table = name == "table";
    let track = matches!(name, "col" | "colgroup");
    let row = matches!(name, "thead" | "tbody" | "tfoot" | "tr");
    if !(cell || table || track || row || name == "hr") {
        return;
    }
    // Zero is a size on columns, rules, groups and rows. Elsewhere the
    // Standard ignores it.
    let size = |key: &str, zero: bool| {
        dimension(get(key)?)
            .filter(|size| zero || !matches!(size, Measure::Px(0.) | Measure::Percent(0.)))
    };
    // A column group has no width attribute of its own.
    if !row
        && name != "colgroup"
        && let Some(size) = size("width", !(cell || table))
    {
        style.dimensions.set_width(size);
    }
    if table || name == "hr" {
        position(get("align"), table, style);
    }
    if table {
        if let Some(gap) = get("cellspacing").and_then(integer) {
            let draft = style.visual.get_or_insert_with(Default::default);
            draft.spacing = Some(Value(Spacing::px(gap)));
        }
        if let Some(width) = border(attributes) {
            style.border = Border::solid(width, Color::Current);
        }
    }
    if !(cell || table || row) {
        return;
    }
    if let Some(size) = size("height", !cell) {
        style.dimensions.set_height(size);
    }
    if let Some(color) = get("bgcolor").and_then(super::color::legacy) {
        style.background = Value(Color::Rgba(color));
    }
    if table {
        return;
    }
    if let Some(align) = get("align").and_then(|v| {
        choose(
            v,
            [
                ("left", TextAlign::Left.into()),
                ("right", Placement::RIGHT),
                ("center", Placement::CENTER),
                ("middle", Placement::CENTER),
                ("absmiddle", Placement::CENTER),
            ],
        )
    }) {
        style.text.align = Value(align);
    }
    if cell && attributes.contains_key("nowrap") {
        style.text.white_space = Value(WhiteSpace::NoWrap);
    }
    if let Some(align) = get("valign").and_then(|v| {
        choose(
            v,
            [
                ("top", VerticalAlign::Top),
                ("middle", VerticalAlign::Middle),
                ("bottom", VerticalAlign::Bottom),
                ("baseline", VerticalAlign::Baseline),
            ],
        )
    }) {
        style.vertical = Value(align);
    }
}

/// `align` on the elements that take nothing else from this module.
pub(super) fn align(name: &str, attributes: &Attributes, style: &mut Specified) {
    if attributes.is_empty() {
        return;
    }
    if matches!(name, "font" | "body" | "img") {
        legacy::apply(name, attributes, style);
    }
    if name == "br"
        && let Some(sides) = attributes.get("clear").and_then(|v| Sides::attribute(v))
    {
        let visual = style.visual.get_or_insert_with(Default::default);
        visual.extra.get_or_insert_with(Default::default).clear = Value(sides);
    }
    let Some(value) = attributes.get("align") else {
        return;
    };
    let text = |middle| {
        choose(
            value,
            [
                ("left", TextAlign::Left),
                ("center", TextAlign::Center),
                (middle, TextAlign::Center),
                ("right", TextAlign::Right),
            ],
        )
    };
    match name {
        // A division aligns its child boxes as well as its text.
        "div" => {
            if let Some(align) = text("middle") {
                style.text.align = Value(match align {
                    TextAlign::Center => Placement::CENTER,
                    TextAlign::Right => Placement::RIGHT,
                    align => align.into(),
                });
            }
        }
        "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            if let Some(align) = text("center") {
                style.text.align = Value(align.into());
            }
        }
        "img" => {
            if let Some(side) = choose(value, [("left", Float::Left), ("right", Float::Right)]) {
                style.float = Value(side);
            }
        }
        _ => {}
    }
}

fn choose<T, const N: usize>(value: &str, names: [(&str, T); N]) -> Option<T> {
    names
        .into_iter()
        .find_map(|(name, v)| value.eq_ignore_ascii_case(name).then_some(v))
}

/// A table moves as a box. Its contents keep their own alignment.
fn position(align: Option<&str>, table: bool, style: &mut Specified) {
    let Some(side) = align.and_then(|v| choose(v, [("left", 0), ("center", 1), ("right", 2)]))
    else {
        return;
    };
    match (table, side) {
        (true, 0) => style.float = Value(Float::Left),
        (true, 2) => style.float = Value(Float::Right),
        _ => style.dimensions.place(side != 0, side != 2),
    }
}

/// `cellpadding` and a nonzero `border` on a table style its cells.
fn from_table(table: &Attributes, style: &mut Specified) {
    if table.is_empty() {
        return;
    }
    if let Some(padding) = table.get("cellpadding").and_then(|v| integer(v)) {
        style.dimensions.pad(padding);
    }
    if border(table).is_some() {
        style.border = Border::solid(1., Color::Current);
    }
}

/// The table that a cell belongs to, at most three ancestors up. A cell of
/// a nested table stops at the nearest one, so depth adds no work.
fn table_of(doc: &Document, mut id: Option<NodeId>) -> Option<&Attributes> {
    for _ in 0..3 {
        let (name, attributes) = element(doc, id)?;
        match name {
            "table" => return Some(attributes),
            "tr" | "thead" | "tbody" | "tfoot" => id = doc.get(id?)?.parent,
            _ => return None,
        }
    }
    None
}

/// Nonzero outer border width. A present but unreadable value means 1 px.
fn border(table: &Attributes) -> Option<f64> {
    let width = integer(table.get("border")?).unwrap_or(1.);
    (width > 0.).then_some(width)
}

fn space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0c' | '\r')
}

/// HTML's non-negative integer. Text after the digits is ignored.
pub(super) fn integer(text: &str) -> Option<f64> {
    let text = text.trim_start_matches(space);
    let negative = text.starts_with('-');
    let text = text.strip_prefix(['-', '+']).unwrap_or(text);
    let value = digits(text)?.0;
    (!negative || value == 0.).then_some(value)
}

/// An HTML dimension: pixels, or a percentage before a `%`.
pub(in crate::css) fn dimension(text: &str) -> Option<Measure> {
    let (whole, rest) = digits(text.trim_start_matches(space))?;
    let mut value = whole;
    let mut rest = rest;
    if let Some(tail) = rest.strip_prefix('.') {
        let end = tail.find(|c: char| !c.is_ascii_digit());
        let end = end.unwrap_or(tail.len());
        // An attribute may carry any number of digits. Past 17 they cannot
        // change the result, so they are never copied or parsed.
        let shown = &tail[..end.min(17)];
        if !shown.is_empty() {
            value += format!("0.{shown}").parse::<f64>().ok()?;
        }
        rest = &tail[end..];
    }
    let value = value.min(MAX);
    Some(if rest.starts_with('%') {
        Measure::Percent(value)
    } else {
        Measure::Px(value)
    })
}

fn digits(text: &str) -> Option<(f64, &str)> {
    let end = text.find(|c: char| !c.is_ascii_digit());
    let (number, rest) = text.split_at(end.unwrap_or(text.len()));
    if number.is_empty() {
        return None;
    }
    let value = number
        .bytes()
        .fold(0., |n, b| (n * 10. + f64::from(b - b'0')).min(MAX));
    Some((value, rest))
}
