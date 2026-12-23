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
mod selector;
#[cfg(test)]
mod tests;
mod token;
mod typography;
#[cfg(test)]
mod typography_tests;
mod units;

use crate::layout::Font;
use border::Border;
use color::Color;
use declaration::{Choice::*, Specified};
use dimensions::Dimensions;
pub use dimensions::Length;
pub use display::Display;
pub use edges::Edges;
use lengths::BoxLengths;
use typography::{INITIAL_SIZE, NORMAL, Text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhiteSpace {
    Normal,
    Pre,
    NoWrap,
    PreLine,
}

impl WhiteSpace {
    pub fn collapses(self) -> bool {
        self != Self::Pre
    }

    pub fn wraps(self) -> bool {
        matches!(self, Self::Normal | Self::PreLine)
    }
}

/// Colors use 0xRRGGBBAA, including the alpha byte for transparent backgrounds.
#[derive(Debug, Clone, PartialEq)]
pub struct Computed {
    pub display: Display,
    lengths: BoxLengths,
    pub border_width: Edges<f64>,
    pub border_color: u32,
    pub font: Font,
    pub line_height: f64,
    pub underline: bool,
    pub white_space: WhiteSpace,
    pub color: u32,
    pub background: u32,
}

impl Default for Computed {
    fn default() -> Self {
        Self {
            display: Display::Inline,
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
            white_space: WhiteSpace::Normal,
            color: 0x000000ff,
            background: 0,
        }
    }
}

fn defaults(name: &str, link: bool, query_width: Option<f64>) -> Specified {
    let display = match name {
        "html" | "body" | "div" | "main" | "section" | "header" | "footer" | "aside"
        | "article" | "nav" | "form" | "address" | "hr" | "p" | "pre" | "ol" | "ul" | "li"
        | "blockquote" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => Display::Block,
        _ => Display::Inline,
    };
    Specified {
        display: Value(display),
        inline_size: Initial,
        dimensions: Dimensions::defaults(name),
        border: Border::initial(),
        text: Text::defaults(name, link, query_width),
        color: if link {
            Value(Color::Rgba(0x0000eeff))
        } else {
            Inherit
        },
        background: Initial,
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
        let &(_, parent_factor, parent_solid, context) =
            ancestors.last().expect("preorder includes every parent");
        let root = node.parent == Some(doc.root());
        let parent = node
            .parent
            .and_then(|id| styles.get(&id))
            .unwrap_or(&initial);
        let mut specified = defaults(
            name,
            name == "a" && attributes.contains_key("href"),
            context.query_width,
        );
        let inline = if policy.block_attributes {
            ""
        } else {
            attributes.get("style").map_or("", String::as_str)
        };
        cascade::apply(doc, id, &sheets, inline, &mut specified);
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
                .adjusted(name, root)
        };
        let mut result = Computed {
            display,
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
        ancestors.push((id, factor, solid, child_context));
        styles.insert(id, result);
    }
    styles
}
