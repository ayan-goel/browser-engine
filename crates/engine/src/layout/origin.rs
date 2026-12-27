//! Provisional static positions exist only until their boxes are placed.
use super::Rect;
use crate::html::NodeId;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Origin {
    pub id: NodeId,
    pub link: Option<usize>,
    pub x: f64,
    pub y: f64,
    // Only a relative ancestor needs to retain its padding box after
    // returning to ordinary flow. The viewport needs no allocation.
    pub region: Option<Box<Region>>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Region {
    pub padding: Rect,
    pub clip: Option<Rect>,
}

impl Origin {
    pub fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
        if let Some(region) = &mut self.region {
            region.padding.x += dx;
            region.padding.y += dy;
            if let Some(clip) = &mut region.clip {
                clip.x += dx;
                clip.y += dy;
            }
        }
    }

    pub fn enclose(&mut self, padding: Rect, clipped: bool) {
        // The nearest ancestor closes first. Outer clips can restrict
        // visibility further but must not replace its percentage basis.
        let region = self.region.get_or_insert_with(|| {
            Box::new(Region {
                padding,
                clip: None,
            })
        });
        if clipped {
            region.clip = Some(region.clip.map_or(padding, |old| old.intersect(padding)));
        }
    }
}
