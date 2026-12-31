//! Markers that HTML gives lists, their items and collapsible sections.
use super::*;

/// The triangle beside the summary of a section.
pub(in crate::css) fn disclosure(style: &mut Specified, open: bool) {
    style.ua.list = Draft {
        kind: Value(if open {
            ListStyleType::DisclosureOpen
        } else {
            ListStyleType::DisclosureClosed
        }),
        inside: Value(true),
    };
    style.list = style.ua.list;
}

/// `depth` counts the lists around this one, up to two.
pub(in crate::css) fn defaults(
    name: &str,
    depth: usize,
    attributes: &Attributes,
    style: &mut Specified,
) {
    style.ua.list.kind = Value(match (name, depth) {
        ("ol", _) => ListStyleType::Decimal,
        (_, 0) => ListStyleType::Disc,
        (_, 1) => ListStyleType::Circle,
        _ => ListStyleType::Square,
    });
    style.list = style.ua.list;
    hint(name, attributes, style);
}

pub(in crate::css) fn hint(name: &str, attributes: &Attributes, style: &mut Specified) {
    if matches!(name, "ol" | "ul" | "li")
        && let Some(kind) = attributes
            .get("type")
            .and_then(|value| ListStyleType::attribute(name, value))
    {
        style.list.kind = Value(kind);
    }
}

/// Quirk: an item outside every list keeps its marker in the text, where
/// no list indentation leaves room for it. A list inside such an item
/// returns to hanging markers.
pub(in crate::css) fn loose(style: &mut Specified, inside: bool) {
    style.ua.list.inside = Value(inside);
    style.list.inside = Value(inside);
}
