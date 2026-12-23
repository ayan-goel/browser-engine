//! Computed styles for trusted offline fixtures, independent of reader layout.

use crate::html::{Document, NodeId, NodeKind};
use std::collections::HashMap;

mod border;
mod box_sizing;
#[cfg(test)]
mod box_sizing_tests;
#[cfg(test)]
mod box_tests;
mod calc;
#[cfg(test)]
mod calc_tests;
mod cascade;
mod color;
#[cfg(test)]
mod color_tests;
mod computed;
mod container;
mod declaration;
mod dimensions;
mod display;
#[cfg(test)]
mod display_tests;
mod edges;
mod float;
#[cfg(test)]
mod float_tests;
mod lengths;
mod line_calc;
#[cfg(test)]
mod line_tests;
#[cfg(test)]
mod line_value_tests;
#[cfg(test)]
mod list_tests;
mod position;
pub(crate) use position::Position;
mod line_keywords;
#[cfg(test)]
mod media_tests;
#[cfg(test)]
mod overflow_wrap_tests;
#[cfg(test)]
mod position_tests;
#[cfg(test)]
mod ruby_tests;
mod selector;
mod space;
#[cfg(test)]
mod space_trim_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod text_align_tests;
mod token;
mod typography;
#[cfg(test)]
mod typography_tests;
mod units;
mod variables;

pub use box_sizing::BoxSizing;
pub use computed::{Computed, LineHeight};
pub use dimensions::Length;
pub use display::{Display, ListStyleType};
pub use edges::Edges;
pub use float::Float;
pub use selector::SimpleSelector;

pub use line_keywords::{OverflowWrap, TextAlign};
pub use space::{WhiteSpace, WhiteSpaceTrim};
use typography::INITIAL_SIZE;

fn elements(doc: &Document) -> Vec<NodeId> {
    let mut stack = vec![doc.root()];
    let mut ids = Vec::new();
    while let Some(id) = stack.pop() {
        let node = doc.get(id).expect("tree owns every child handle");
        if matches!(node.kind, NodeKind::Element { .. }) {
            ids.push(id);
        }
        stack.extend(node.children.iter().rev());
    }
    ids
}

/// Resolve every element, including hidden ones. The lookup receives the raw
/// href and must return only approved fixture content borrowed for this pass.
pub fn compute<'a>(
    doc: &'a Document,
    linked: &dyn Fn(&str) -> Option<&'a str>,
) -> HashMap<NodeId, Computed> {
    compute_with_policy(doc, linked, InlinePolicy::default())
}

/// Restrictions supplied before any author declarations are parsed.
/// Linked sheets are authorized separately by the resource owner.
#[derive(Default, Clone, Copy)]
pub struct InlinePolicy {
    pub block_elements: bool,
    pub block_attributes: bool,
}

pub fn compute_with_policy<'a>(
    doc: &'a Document,
    linked: &dyn Fn(&str) -> Option<&'a str>,
    policy: InlinePolicy,
) -> HashMap<NodeId, Computed> {
    resolve(doc, linked, policy, None).0
}

/// Compute offline screen styles at a CSS pixel width. Invalid widths
/// ignore media blocks, as in `compute_with_policy`. The flag conservatively
/// requests restyling on resize for any eligible sheet with a media block.
pub fn compute_for_width<'a>(
    doc: &'a Document,
    linked: &dyn Fn(&str) -> Option<&'a str>,
    policy: InlinePolicy,
    width: f64,
) -> (HashMap<NodeId, Computed>, bool) {
    let width = (width.is_finite() && width >= 0.).then_some(width);
    resolve(doc, linked, policy, width)
}

fn resolve<'a>(
    doc: &'a Document,
    linked: &dyn Fn(&str) -> Option<&'a str>,
    policy: InlinePolicy,
    width: Option<f64>,
) -> (HashMap<NodeId, Computed>, bool) {
    let ids = elements(doc);
    let (mut sheets, has_media) = cascade::stylesheets(doc, &ids, linked, policy, width);
    let initial = Computed::default();
    let mut styles = HashMap::with_capacity(ids.len());
    let mut rem = INITIAL_SIZE;
    // Preorder keeps the inheritance stack bounded by HTML nesting depth.
    // Keep only metadata that cannot be recovered from the public values.
    let mut ancestors = vec![(
        doc.root(),
        Edges::all(false),
        container::Context::default(),
        variables::Environment::default(),
    )];
    for id in ids {
        let node = doc.get(id).unwrap();
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        while ancestors
            .last()
            .is_some_and(|entry| Some(entry.0) != node.parent)
        {
            ancestors.pop();
        }
        let &(_, parent_solid, context, ref inherited) =
            ancestors.last().expect("preorder includes every parent");
        if let Some(positions) = &mut sheets.positions {
            positions.advance(doc, node.parent.unwrap(), ancestors.len());
        }
        let root = node.parent == Some(doc.root());
        let parent = node
            .parent
            .and_then(|id| styles.get(&id))
            .unwrap_or(&initial);
        let control = crate::html::Control::read(name, attributes);
        let mut specified = declaration::defaults(name, attributes, control, context.query_width);
        let inline = if policy.block_attributes {
            ""
        } else {
            attributes.get("style").map_or("", String::as_str)
        };
        let variables = sheets.apply(doc, id, name, inline, &mut specified, inherited);
        let declared = specified
            .display
            .resolve(initial.display, parent.display, |v| v);
        let position = specified
            .position
            .resolve(initial.position, parent.position, |v| v)
            .for_display(declared);
        // CSS 2.2 §9.7 resolves out-of-flow positioning before float.
        // An explicit inherit must also see none on a positioned parent.
        let float = if position == Position::Static {
            specified.float.resolve(Float::None, parent.float(), |v| v)
        } else {
            Float::None
        };
        // Source text must remain hidden even under a universal display rule.
        let display = if control == Some(crate::html::Control::Hidden)
            || attributes.contains_key("hidden")
            || matches!(
                name.as_str(),
                "head" | "style" | "script" | "title" | "meta" | "link" | "base" | "template"
            ) {
            Display::None
        } else {
            declared.adjusted(
                name,
                root,
                context,
                position != Position::Static || float != Float::None,
            )
        };
        let mut result = Computed {
            display,
            position,
            list_style_type: specified.list_style_type.resolve(
                initial.list_style_type,
                parent.list_style_type,
                |v| v,
            ),
            ..initial.clone()
        };
        specified
            .text
            .resolve(parent, rem, root, specified.wrap, &mut result);
        result.set_float(float);
        if root {
            rem = result.font.size;
        }
        // Font-relative signs need the winning sizes. Freeze the foreground
        // before resolving currentcolor in backgrounds and borders.
        let em = result.font.size;
        result.color = specified.color.resolve(initial.color, parent.color, |c| {
            c.resolve(parent.color, em, rem)
        });
        result.background = specified
            .background
            .resolve(0, parent.background, |c| c.resolve(result.color, em, rem));
        let sizing = specified
            .sizing
            .resolve(initial.box_sizing(), parent.box_sizing(), |v| v);
        specified
            .dimensions
            .resolve(name, parent, rem, sizing, &mut result);
        let solid = specified
            .border
            .resolve(parent, parent_solid, rem, &mut result);
        let child_context = context.descend(specified.inline_size, &result);
        ancestors.push((id, solid, child_context, variables));
        styles.insert(id, result);
    }
    (styles, has_media)
}
