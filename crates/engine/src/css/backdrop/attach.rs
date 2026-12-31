//! Give every layer its picture before layout, so that boxes only carry the
//! number of their first layer and the painter owns the rest.
use super::{Area, Art, Layer, Size, Stack, Tiling};
use crate::css::{Computed, gradient::Ramp, object::Offset};
use crate::html::NodeId;
use crate::image::Images;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) enum Fill {
    /// An index into the document's pictures.
    Picture(usize),
    Ramp(Arc<Ramp>),
}

/// One layer as the painter needs it.
#[derive(Clone)]
pub(crate) struct Backdrop {
    pub fill: Fill,
    pub position: [Offset; 2],
    pub size: Size<Offset>,
    pub repeat: [Tiling; 2],
    pub origin: Area,
    pub clip: Area,
    /// Replaces every color, which turns a picture into a stencil.
    pub tint: Option<u32>,
    /// How many layers of the same box follow. They lie on top.
    pub more: u32,
}

/// Look up each address in the backgrounds and masks of these styles. A
/// layer without its picture leaves the others in place.
pub fn attach(
    styles: &mut HashMap<NodeId, Computed>,
    images: &mut Images,
    lookup: &mut dyn FnMut(&mut Images, &str) -> Option<usize>,
) {
    let mut ids: Vec<_> = styles
        .iter()
        .filter(|(_, s)| s.backdrop().is_some() || s.stencil().is_some())
        .map(|(id, _)| *id)
        .collect();
    // Lookups can run out of an allowance, so their order must not depend
    // on how the map happens to store its entries.
    ids.sort_unstable();
    for id in ids {
        let style = styles.get_mut(&id).expect("listed just above");
        let tint = match style.gradient() {
            // A fade under a stencil keeps the color of its first side.
            Some(line) => line.start,
            None => style.background,
        };
        let effects = style.effects_mut().expect("a stack lives there");
        for (stack, tint) in [
            (&mut effects.backdrop, None),
            (&mut effects.stencil, Some(tint)),
        ] {
            if let Some(stack) = stack {
                place(stack, tint, images, lookup);
            }
        }
    }
}

fn place(
    stack: &mut Stack,
    tint: Option<u32>,
    images: &mut Images,
    lookup: &mut dyn FnMut(&mut Images, &str) -> Option<usize>,
) {
    let mut found = Vec::new();
    // The first layer lies on top, so the painter wants them reversed.
    for layer in stack.layers.iter().rev() {
        let fill = match &layer.art {
            Art::Ramp(ramp) => Fill::Ramp(ramp.clone()),
            Art::Url(name) => match lookup(images, name) {
                Some(index) => Fill::Picture(index),
                None => continue,
            },
        };
        let Layer {
            position,
            size,
            repeat,
            origin,
            clip,
            ..
        } = *layer;
        found.push(Backdrop {
            fill,
            position,
            size,
            repeat,
            origin,
            clip,
            tint,
            more: 0,
        });
    }
    let count = found.len() as u32;
    for (i, layer) in found.iter_mut().enumerate() {
        layer.more = count - 1 - i as u32;
    }
    stack.at = images.back(found);
}

impl Computed {
    /// Addresses of the pictures behind this box.
    pub fn picture_references(&self) -> impl Iterator<Item = &str> {
        [self.backdrop(), self.stencil()]
            .into_iter()
            .flatten()
            .flat_map(|stack| stack.layers.iter())
            .filter_map(|layer| match &layer.art {
                Art::Url(name) => Some(&**name),
                Art::Ramp(_) => None,
            })
    }
}
