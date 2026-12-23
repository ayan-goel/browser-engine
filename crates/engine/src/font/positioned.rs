use super::{Font, FontError::*, MAX_SCALARS, Mask, Result, raster, shapes::Shape};
use std::sync::Arc;

/// One horizontal glyph from a trusted shaper using this face's design
/// units. Positive offsets move right and up. Only the advance moves the pen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PositionedGlyph {
    pub id: u32,
    /// Byte index of the cluster start in the original UTF-8 run.
    pub cluster: u32,
    pub x_offset: i32,
    pub y_offset: i32,
    pub x_advance: i32,
}

struct Placement {
    id: u16,
    x: i32,
    y: i32,
}

impl Font<'_> {
    /// Rasterize a nonempty offline RTL run in the supplied visual order.
    /// The caller must use the same font bytes and reject vertical advances.
    /// No reshaping, fallback or bidirectional reordering takes place here.
    pub fn rasterize_rtl(
        &self,
        text: &str,
        px: f64,
        glyphs: &[PositionedGlyph],
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Mask> {
        if cancelled() {
            return Err(Cancelled);
        }
        let scale = self.scale(px)?;
        let (positions, advance) = self.rtl_positions(text, glyphs)?;
        raster::render(
            positions,
            f64::from(advance) * scale,
            scale,
            cancelled,
            |glyph, work| {
                let shape = Shape::new(self, glyph.id, scale, glyph.y, work)?;
                Ok((f64::from(glyph.x) * scale, Arc::new(shape)))
            },
        )
    }

    fn rtl_positions(
        &self,
        text: &str,
        glyphs: &[PositionedGlyph],
    ) -> Result<(Vec<Placement>, i32)> {
        if text.is_empty() || glyphs.is_empty() {
            return Err(Malformed);
        }
        // Substitution can expand or contract a cluster. Bound both sides
        // independently before allocating placements or decoding outlines.
        if glyphs.len() > MAX_SCALARS || text.chars().nth(MAX_SCALARS).is_some() {
            return Err(Limit);
        }
        let mut positions = Vec::new();
        positions
            .try_reserve_exact(glyphs.len())
            .map_err(|_| Limit)?;
        let mut previous = text.len() - 1;
        let mut pen = 0;
        let em = self.units as i32;
        let component = -4 * em..=4 * em;
        let extent = -4096 * em..=4096 * em;
        for glyph in glyphs {
            let cluster = glyph.cluster as usize;
            if cluster > previous
                || !text.is_char_boundary(cluster)
                || glyph.id == 0
                || glyph.id >= u32::from(self.count)
            {
                return Err(Malformed);
            }
            previous = cluster;
            // INVARIANT: The face has at most 16,384 units per em. With
            // the prior pen bounded, either addition fits in signed i32.
            if !component.contains(&glyph.x_offset)
                || !component.contains(&glyph.y_offset)
                || !component.contains(&glyph.x_advance)
            {
                return Err(Limit);
            }
            let x = pen + glyph.x_offset;
            pen += glyph.x_advance;
            if !extent.contains(&x) || !extent.contains(&pen) {
                return Err(Limit);
            }
            positions.push(Placement {
                id: glyph.id as u16,
                x,
                y: glyph.y_offset,
            });
        }
        Ok((positions, pen))
    }
}
