//! Normal flow over a document-scoped map of computed fixture styles.
use crate::css::{Computed, Display, Float, Length, Natural, WhiteSpace};
use crate::html::{Insertion, NodeId, NodeKind, Overlay};
use crate::layout::{Font, Item, Paint, Rect, Run, Scene};
use crate::map::HashMap;

mod aspect;
mod atomic;
mod boxes;
mod canvas;
mod crop;
mod flex;
mod floats;
mod form;
mod fragments;
mod grid;
mod group;
mod inline;
mod input;
mod limits;
mod lines;
mod links;
mod marker;
mod picture;
mod position;
mod raise;
mod relative;
mod replacement;
mod ruby;
mod run_in;
mod seat;
mod spacing;
mod stack;
mod sticky;
mod table;
mod tracks;
mod transform;
mod trim;
use input::{Flow, Input, Measure};
pub use input::{ScrollOffset, layout, with_images, with_scroll_offsets, with_targets};
use picture::Graphic;
pub use picture::Picture;
#[cfg(test)]
mod tests;

use boxes::{Block, BoxStart};
use inline::{Inline, InlineBox};
use limits::Phase;
use lines::Lines;
use replacement::Replacement;

mod visit;
use visit::Visit;

mod traversal;
use traversal::{Legend, walk};
