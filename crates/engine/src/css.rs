//! Computed styles for trusted offline fixtures, independent of reader layout.

use crate::html::{Document, NodeId, NodeKind};
use crate::map::HashMap;

mod aspect;
pub(crate) use aspect::Aspect;
mod backdrop;
pub use backdrop::attach;
pub(crate) use backdrop::{Area, Backdrop, Fill, Size, Tiling};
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
mod crop;
mod declaration;
mod decoration;
mod dimensions;
pub(crate) use dimensions::Hug;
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
mod integrity;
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
pub(crate) use object::{Fit, Offset};
mod overflow;
mod position;
mod quirks;
mod radius;
mod resolve;
pub(crate) use position::Position;
use resolve::resolve;
mod gradient;
pub(crate) use gradient::Shade;
mod ink;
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
mod simplify;
mod space;
#[cfg(test)]
mod space_trim_tests;
mod spelling;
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
use cascade::View;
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
use typography::{Faces, INITIAL_SIZE};

/// One color as a drawing's attribute spells it.
pub(crate) fn paint(text: &str, current: u32) -> Option<u32> {
    if text.len() > 256 {
        return None;
    }
    let tokens = token::tokenize(text);
    let color = color::Color::parse(token::trim(&tokens))?;
    Some(color.resolve(current, INITIAL_SIZE, INITIAL_SIZE))
}

/// Parts of drawings that rules can reach in one document.
const MAX_PARTS: usize = 20_000;

/// The text of a sheet by the address a page or another sheet gives it.
/// Whether a file is the one that an `integrity` attribute describes.
pub fn integrity_holds(attribute: &str, file: &str) -> bool {
    integrity::holds(attribute, file)
}

pub type Linked<'r, 'a> = &'r dyn Fn(&str) -> Option<&'a str>;

fn elements(doc: &Document) -> Vec<NodeId> {
    let mut stack = vec![(doc.root(), false)];
    let mut ids = Vec::new();
    let mut parts = 0;
    while let Some((id, drawn)) = stack.pop() {
        let node = doc.get(id).expect("tree owns every child handle");
        match node.kind {
            // HTML inside a drawing has no box either and no style of its own.
            NodeKind::Element { .. } if drawn => continue,
            NodeKind::Element { .. } => ids.push(id),
            // Rules can color the parts of a drawing. They have no boxes, and
            // a page made of drawings must not starve its own text.
            NodeKind::Foreign { .. } if parts < MAX_PARTS => {
                parts += 1;
                ids.push(id);
            }
            NodeKind::Foreign { .. } => continue,
            _ => {}
        }
        let inside = matches!(node.kind, NodeKind::Foreign { .. });
        stack.extend(node.children.iter().rev().map(|id| (*id, inside)));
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
    /// The caller compared every described sheet with its `integrity` itself,
    /// since it hands out text that differs from the file.
    pub sheets_checked: bool,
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
    let view = View {
        width,
        height: None,
    };
    resolve(doc, linked, policy, view.valid())
}

/// The same with the height of the window, for queries and units about it.
pub fn compute_for_view<'a>(
    doc: &'a Document,
    linked: &dyn Fn(&str) -> Option<&'a str>,
    policy: InlinePolicy,
    (width, height): (f64, f64),
) -> HashMap<NodeId, Computed> {
    let view = View {
        width,
        height: Some(height),
    };
    resolve(doc, linked, policy, view.valid()).0
}

/// Whether a `media` attribute holds for a window of this size.
pub fn media_holds(query: &str, (width, height): (f64, f64)) -> bool {
    let view = View {
        width,
        height: Some(height),
    };
    cascade::holds(&token::stylesheet(query), view)
}

/// The width of a picture's place that its `sizes` attribute states, for a
/// window of this size. HTML §4.8.4.2.2 uses the first condition that holds.
pub fn stated_width(sizes: &str, view: (f64, f64)) -> f64 {
    let window = cascade::View {
        width: view.0,
        height: Some(view.1),
    };
    units::within(Some((view.0, Some(view.1))), || {
        let tokens = token::tokenize(sizes);
        let mut entries = tokens.split(|t| *t == token::Token::Delim(','));
        entries
            .find_map(|entry| {
                let (length, condition) = token::trim(entry).split_last()?;
                let holds = condition.is_empty() || cascade::holds(condition, window);
                // Units of the window become pixels here, as in a sheet.
                let simple = simplify::simplify(&[*length]);
                let size = match &simple {
                    Some(parts) => dimensions::edge(&variables::tokens(parts)?, true)?,
                    None => dimensions::edge(&[*length], true)?,
                };
                let px = size.resolve(16., 16.).pixels(Some(view.0))?;
                (holds && px > 0.).then_some(px)
            })
            .unwrap_or(view.0)
    })
}

/// References of the sheets this view needs, without computing any style.
pub fn sheet_references<'a>(
    doc: &'a Document,
    policy: InlinePolicy,
    (width, height): (f64, f64),
    linked: Option<Linked<'_, 'a>>,
) -> Vec<&'a str> {
    let view = View {
        width,
        height: Some(height),
    };
    cascade::references(doc, &elements(doc), policy, view.valid(), linked)
}
