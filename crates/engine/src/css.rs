//! Computed styles for trusted offline fixtures, independent of reader layout.

use crate::html::{Document, NodeId, NodeKind};
use std::collections::HashMap;

mod border;
#[cfg(test)]
mod box_tests;
mod calc;
#[cfg(test)]
mod calc_tests;
mod cascade;
mod color;
#[cfg(test)]
mod color_tests;
mod container;
mod declaration;
mod dimensions;
mod display;
#[cfg(test)]
mod display_tests;
mod edges;
mod lengths;
mod line_calc;
#[cfg(test)]
mod line_tests;
#[cfg(test)]
mod list_tests;
#[cfg(test)]
mod ruby_tests;
mod selector;
mod space;
#[cfg(test)]
mod space_trim_tests;
#[cfg(test)]
mod tests;
mod token;
mod typography;
#[cfg(test)]
mod typography_tests;
mod units;
mod variables;

use crate::layout::Font;
pub use dimensions::Length;
pub use display::{Display, ListStyleType};
pub use edges::Edges;
use lengths::BoxLengths;
pub use space::WhiteSpaceTrim;
use typography::{INITIAL_SIZE, NORMAL};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhiteSpace {
    Normal,
    Pre,
    NoWrap,
    PreLine,
    PreWrap,
    BreakSpaces,
    PreserveBreaksNoWrap,
}

impl WhiteSpace {
    pub fn collapses(self) -> bool {
        !matches!(self, Self::Pre | Self::PreWrap | Self::BreakSpaces)
    }

    pub fn wraps(self) -> bool {
        matches!(
            self,
            Self::Normal | Self::PreLine | Self::PreWrap | Self::BreakSpaces
        )
    }

    pub(crate) fn preserves_breaks(self) -> bool {
        !matches!(self, Self::Normal | Self::NoWrap)
    }
}

/// Colors use 0xRRGGBBAA, including the alpha byte for transparent backgrounds.
#[derive(Debug, Clone, PartialEq)]
pub struct Computed {
    pub display: Display,
    pub list_style_type: ListStyleType,
    lengths: BoxLengths,
    pub border_width: Edges<f64>,
    pub border_color: u32,
    pub font: Font,
    pub line_height: f64,
    pub underline: bool,
    spacing: space::Spacing,
    pub color: u32,
    pub background: u32,
}

impl Default for Computed {
    fn default() -> Self {
        Self {
            display: Display::Inline,
            list_style_type: ListStyleType::Disc,
            lengths: BoxLengths::new(
                Length::Auto,
                Length::Auto,
                Edges::all(Length::Px(0.)),
                Edges::all(Length::Px(0.)),
            ),
            border_width: Edges::all(0.),
            border_color: 0x000000ff,
            font: Font {
                size: INITIAL_SIZE,
                ..Font::default()
            },
            line_height: INITIAL_SIZE * NORMAL,
            underline: false,
            spacing: space::Spacing::new(WhiteSpace::Normal, WhiteSpaceTrim::default()),
            color: 0x000000ff,
            background: 0,
        }
    }
}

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
    let ids = elements(doc);
    let sheets = cascade::stylesheets(doc, &ids, linked, policy);
    let initial = Computed::default();
    let mut styles = HashMap::with_capacity(ids.len());
    let mut rem = INITIAL_SIZE;
    // Preorder keeps the inheritance stack bounded by HTML nesting depth.
    // Keep only metadata that cannot be recovered from the public values.
    let mut ancestors = vec![(
        doc.root(),
        Some(NORMAL),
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
        let &(_, parent_factor, parent_solid, context, ref inherited) =
            ancestors.last().expect("preorder includes every parent");
        let root = node.parent == Some(doc.root());
        let parent = node
            .parent
            .and_then(|id| styles.get(&id))
            .unwrap_or(&initial);
        let mut specified = declaration::defaults(
            name,
            name == "a" && attributes.contains_key("href"),
            context.query_width,
        );
        let inline = if policy.block_attributes {
            ""
        } else {
            attributes.get("style").map_or("", String::as_str)
        };
        let variables = cascade::apply(doc, id, &sheets, inline, &mut specified, inherited);
        // Source text must remain hidden even under a universal display rule.
        let display = if attributes.contains_key("hidden")
            || matches!(
                name.as_str(),
                "head" | "style" | "script" | "title" | "meta" | "link" | "base" | "template"
            ) {
            Display::None
        } else {
            specified
                .display
                .resolve(initial.display, parent.display, |v| v)
                .adjusted(name, root, context.in_run_in, context.grid_item)
        };
        let mut result = Computed {
            display,
            list_style_type: specified.list_style_type.resolve(
                initial.list_style_type,
                parent.list_style_type,
                |v| v,
            ),
            ..initial.clone()
        };
        let factor = specified
            .text
            .resolve(parent, parent_factor, rem, root, &mut result);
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
        specified.dimensions.resolve(parent, rem, &mut result);
        let solid = specified
            .border
            .resolve(parent, parent_solid, rem, &mut result);
        let child_context = context.descend(specified.inline_size, &result);
        ancestors.push((id, factor, solid, child_context, variables));
        styles.insert(id, result);
    }
    styles
}
