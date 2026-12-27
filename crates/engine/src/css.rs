//! Computed styles for trusted offline fixtures, independent of reader layout.

use crate::html::{Document, NodeId, NodeKind};
use std::collections::HashMap;

mod aspect;
pub(crate) use aspect::Aspect;
mod block_align;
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
mod clear;
pub(crate) use clear::Sides;
mod color;
#[cfg(test)]
mod color_tests;
mod computed;
mod container;
mod declaration;
mod decoration;
mod dimensions;
mod display;
#[cfg(test)]
mod display_tests;
mod edges;
mod extra;
mod flex;
pub(crate) use flex::{Align, Basis, Content, Direction, Flex, Wrap};
mod float;
mod grid;
pub(crate) use grid::{Breadth, Flow, Grid, Line, MAX_TRACKS, Repeat, Tracks};
#[cfg(test)]
mod float_tests;
mod generated;
mod graphic;
pub(crate) use graphic::Natural;
mod inline_shift;
mod length;
mod lengths;
mod limits;
pub(crate) use limits::Bounds;
#[cfg(test)]
mod limits_tests;
mod line_calc;
#[cfg(test)]
mod line_tests;
#[cfg(test)]
mod line_value_tests;
mod list_style;
#[cfg(test)]
mod list_tests;
mod object;
pub(crate) use object::Fit;
mod overflow;
mod position;
mod quirks;
mod radius;
mod resolve;
pub(crate) use position::Position;
use resolve::resolve;
mod gradient;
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
mod shadow;
mod space;
#[cfg(test)]
mod space_trim_tests;
mod sticky;
mod table;
mod table_model;
pub(crate) use table_model::Separation;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod text_align_tests;
mod text_spacing;
pub(crate) use text_spacing::TextStyle;
mod token;
mod transform;
pub(crate) use transform::Transform;
mod typography;
#[cfg(test)]
mod typography_tests;
mod ua;
mod units;
mod variables;
mod visual;
pub use gradient::Linear;

pub use box_sizing::BoxSizing;
pub use computed::{Computed, LineHeight};
pub use display::Display;
pub use edges::Edges;
pub use float::Float;
pub use length::Length;
pub use list_style::ListStyleType;
pub use overflow::Overflow;
pub use selector::SimpleSelector;
pub use table::VerticalAlign;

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
        // Content of a boxless foreign element never paints. Charge a
        // drawing for its outer element only, however many shapes it has.
        if !matches!(node.kind, NodeKind::Foreign { .. }) {
            stack.extend(node.children.iter().rev());
        }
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
