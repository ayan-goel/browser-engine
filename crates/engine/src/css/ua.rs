//! User-agent rules from the HTML Standard's rendering section that need
//! more than a name lookup. They fill the slots that author rules replace,
//! so no rule is matched and an element outside this list costs one test.
use super::{
    BoxSizing, Computed, TextAlign, VerticalAlign,
    block_align::Placement,
    border::Border,
    color::Color,
    declaration::{
        Choice::{self, *},
        Specified,
    },
    decoration,
    dimensions::Size,
    graphic, list_style,
    table_model::Separation,
    units::Measure,
};
use crate::html::{Document, NodeId, NodeKind};
use std::collections::BTreeMap;

mod color;
mod hints;
mod legacy;
pub(super) mod quirks;
mod revert;
pub(super) use hints::dimension;
pub(super) use revert::Revert;
#[cfg(test)]
mod tests;

type Attributes = BTreeMap<String, String>;

const GRAY: Color = Color::Rgba(0x808080ff);

/// UA values of the properties whose rollback cannot be derived from the
/// element name alone, or that share a parser with other properties.
#[derive(Clone, Copy)]
pub(super) struct Base {
    pub align: Choice<Placement>,
    pub vertical: Choice<VerticalAlign>,
    pub sizing: Choice<BoxSizing>,
    pub list: list_style::Draft,
}

impl Default for Base {
    fn default() -> Self {
        Self {
            align: Inherit,
            vertical: Initial,
            sizing: Initial,
            list: Default::default(),
        }
    }
}

/// `border-spacing` and `border-collapse` do not inherit into an HTML table.
pub(super) fn separation(name: &str) -> Option<Separation> {
    (name == "table").then_some(Separation {
        gap: [2.; 2],
        collapse: false,
        fixed: false,
    })
}

/// Edges that the older name table in `Dimensions::defaults` does not cover.
/// Returns the vertical margin in em.
pub(super) fn edges(
    name: &str,
    margin: &mut [Choice<Size>; 4],
    padding: &mut [Choice<Size>; 4],
) -> Option<f64> {
    let px = |n| Value(Size::Length(Measure::Px(n)));
    let em = |n| Value(Size::Length(Measure::Em(n)));
    match name {
        "td" | "th" => *padding = [px(1.); 4],
        "dl" => return Some(1.),
        "dd" => margin[3] = px(40.),
        "figure" => {
            *margin = [px(40.); 4];
            return Some(1.);
        }
        "hr" => {
            *margin = [Value(Size::Auto); 4];
            return Some(0.5);
        }
        "fieldset" => {
            margin[1] = px(2.);
            margin[3] = px(2.);
            *padding = [em(0.35), em(0.75), em(0.625), em(0.75)];
        }
        "legend" => {
            padding[1] = px(2.);
            padding[3] = px(2.);
        }
        _ => {}
    }
    None
}

/// Fill the UA slots, then the legacy attributes above them. Author rules
/// are applied afterwards and win over both.
pub(super) fn apply(
    doc: &Document,
    owner: Option<NodeId>,
    name: &str,
    attributes: &Attributes,
    parent: &Computed,
    style: &mut Specified,
) {
    match name {
        "table" => {
            style.ua.sizing = Value(BoxSizing::BorderBox);
            // Browsers move the table as a box and start its own text afresh.
            if parent.placement().moves_boxes() {
                style.ua.align = Initial;
            }
        }
        "thead" | "tbody" | "tfoot" => style.ua.vertical = Value(VerticalAlign::Middle),
        "tr" => {
            // The parser always supplies a row group. Only an edit can put
            // a row here, and it takes what the group would pass down.
            let direct = element(doc, owner).is_some_and(|(parent, _)| parent == "table");
            style.ua.vertical = if direct {
                Value(VerticalAlign::Middle)
            } else {
                Inherit
            };
        }
        "td" => style.ua.vertical = Inherit,
        "th" => {
            style.ua.vertical = Inherit;
            // Alignment chosen on an ancestor reaches a heading unchanged.
            if parent.text_align() == TextAlign::Start {
                style.ua.align = Value(TextAlign::Center.into());
            }
        }
        "dl" | "ol" | "ul" | "dir" | "menu" => {
            let (nested, depth) = nesting(doc, owner);
            if nested {
                style.dimensions.drop_margin([true; 2]);
            }
            if name != "dl" {
                list_style::defaults(name, depth, attributes, style);
            }
            return;
        }
        "li" => return list_style::hint(name, attributes, style),
        "summary" => {
            let owner = owner.and_then(|id| doc.get(id));
            let open = |kind: &NodeKind| matches!(kind, NodeKind::Element { attributes, .. } if attributes.contains_key("open"));
            let open = !doc.folds() || owner.is_some_and(|node| open(&node.kind));
            return list_style::disclosure(style, open);
        }
        "dialog" if !attributes.contains_key("open") => style.display = Value(super::Display::None),
        "sub" => style.ua.vertical = Value(VerticalAlign::Sub),
        "sup" => style.ua.vertical = Value(VerticalAlign::Super),
        "s" | "strike" | "del" => return decoration::strike(style),
        "svg" => {
            let size = |key: &str| graphic::length(attributes.get(key)?);
            if let Some(width) = size("width") {
                style.dimensions.set_width(width);
            }
            if let Some(height) = size("height") {
                style.dimensions.set_height(height);
            }
        }
        // The frame keeps its place on the page and never loads anything.
        "iframe" => {
            let size = |key: &str| hints::dimension(attributes.get(key)?);
            if let Some(width) = size("width") {
                style.dimensions.set_width(width);
            }
            if let Some(height) = size("height") {
                style.dimensions.set_height(height);
            }
            let plain = attributes
                .get("frameborder")
                .is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("no"));
            if !plain {
                style.border = Border::solid(2., Color::Current);
            }
        }
        "caption" => style.ua.align = Value(TextAlign::Center.into()),
        "center" => style.ua.align = Value(Placement::CENTER),
        "col" | "colgroup" => {}
        // Groove and inset need two shades. One solid line keeps the size.
        "hr" => {
            style.color = Value(GRAY);
            style.border = Border::solid(1., Color::Current);
        }
        "fieldset" => style.border = Border::solid(2., Color::Rgba(0xc0c0c0ff)),
        "mark" => {
            style.color = Value(Color::Rgba(0x000000ff));
            style.background = Value(Color::Rgba(0xffff00ff));
        }
        _ => return hints::align(name, attributes, style),
    }
    style.sizing = style.ua.sizing;
    style.vertical = style.ua.vertical;
    style.text.align = style.ua.align;
    hints::apply(doc, owner, name, attributes, style);
}

/// Whether a list lies inside another, which removes its margins, and how
/// many lists other than `dl` surround it, up to the two that matter.
fn nesting(doc: &Document, mut id: Option<NodeId>) -> (bool, usize) {
    // Tree depth is limited, and only a list element asks.
    let (mut nested, mut depth) = (false, 0);
    while let Some((name, _)) = element(doc, id) {
        if matches!(name, "ol" | "ul" | "dir" | "menu") {
            nested = true;
            depth += 1;
            if depth == 2 {
                break;
            }
        }
        nested |= name == "dl";
        id = id.and_then(|id| doc.get(id)?.parent);
    }
    (nested, depth)
}

/// The Standard keeps a form out of a table's layout even under author
/// rules. The parser leaves such a form empty, and it would add a cell.
pub(super) fn stray_form(doc: &Document, owner: Option<NodeId>, name: &str) -> bool {
    name == "form"
        && element(doc, owner).is_some_and(|(parent, _)| {
            matches!(parent, "table" | "thead" | "tbody" | "tfoot" | "tr")
        })
}

fn element(doc: &Document, id: Option<NodeId>) -> Option<(&str, &Attributes)> {
    match &doc.get(id?)?.kind {
        NodeKind::Element { name, attributes } => Some((name, attributes)),
        _ => None,
    }
}
