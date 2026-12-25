//! Fade a finished group against a copy of what lay beneath it.
//!
//! The frame is always opaque. Painting a group straight onto it and then
//! mixing each pixel with its earlier value gives the same color as an
//! isolated transparent layer, with no second blending mode.
use super::{Frame, PaintError, Rect, Scene, text, visible_box};
use crate::layout::Paint;
use std::ops::Range;

const MAX_DEPTH: usize = 16;
/// Copies held at once share the ceiling of one frame.
const MAX_BYTES: usize = 128 << 20;
/// Pixels mixed in one frame, in multiples of its size.
const MAX_FRAMES: usize = 16;

struct Backdrop {
    columns: Range<usize>,
    rows: Range<usize>,
    pixels: Vec<u8>,
    alpha: u8,
}

/// Open groups and the work they have already claimed.
#[derive(Default)]
pub(super) struct Groups {
    open: Vec<Backdrop>,
    bytes: usize,
    mixed: usize,
}

impl Groups {
    /// Save the area a group can touch. Return the item to resume from: the
    /// next one, or the end of a group that leaves no ink in this window.
    pub fn begin(
        &mut self,
        frame: &mut Frame,
        scene: &Scene,
        (index, alpha): (usize, u8),
        scroll: f64,
    ) -> Result<usize, PaintError> {
        let end = matching(scene, index).ok_or(PaintError::InvalidGeometry)?;
        let area = if alpha == 0 {
            None
        } else {
            extent(frame, scene, index + 1..end, scroll)?
        };
        let Some((columns, rows)) = area
            .map(|area| frame.cover(area))
            .filter(|(columns, rows)| !columns.is_empty() && !rows.is_empty())
        else {
            return Ok(end + 1);
        };
        // INVARIANT: Check the copy and the mixing work before either
        // happens. A failed check leaves only a discarded frame behind.
        let count = columns.len() * rows.len();
        let limit = (frame.pixels.len() / 4).saturating_mul(MAX_FRAMES);
        self.bytes += count * 4;
        self.mixed += count;
        if self.open.len() == MAX_DEPTH || self.bytes > MAX_BYTES || self.mixed > limit {
            return Err(PaintError::Limit);
        }
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(count * 4)
            .map_err(|_| PaintError::Limit)?;
        for y in rows.clone() {
            pixels.extend_from_slice(frame.row(y, &columns));
        }
        self.open.push(Backdrop {
            columns,
            rows,
            pixels,
            alpha,
        });
        Ok(index + 1)
    }

    pub fn end(&mut self, frame: &mut Frame) -> Result<(), PaintError> {
        let group = self.open.pop().ok_or(PaintError::InvalidGeometry)?;
        self.bytes -= group.pixels.len();
        let alpha = u16::from(group.alpha);
        let saved = group.pixels.chunks_exact(group.columns.len() * 4);
        for (y, saved) in group.rows.zip(saved) {
            for (pixel, below) in frame.row(y, &group.columns).iter_mut().zip(saved) {
                if pixel != below {
                    let mixed = u16::from(*pixel) * alpha + u16::from(*below) * (255 - alpha);
                    *pixel = ((mixed + 127) / 255) as u8;
                }
            }
        }
        Ok(())
    }
}

fn matching(scene: &Scene, start: usize) -> Option<usize> {
    let mut depth = 0;
    for (index, item) in scene.items.iter().enumerate().skip(start) {
        match item.paint {
            Paint::Group { .. } => depth += 1,
            Paint::GroupEnd => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

/// Smallest rectangle around the visible ink of some items.
fn extent(
    frame: &mut Frame,
    scene: &Scene,
    items: Range<usize>,
    scroll: f64,
) -> Result<Option<Rect>, PaintError> {
    let mut area: Option<Rect> = None;
    for index in items {
        let item = &scene.items[index];
        if matches!(item.paint, Paint::Group { .. } | Paint::GroupEnd) {
            continue;
        }
        frame.view.scroll = scene.item_scroll(index, scroll);
        let Some(clip) = frame.clip(item.clip)? else {
            continue;
        };
        let bounds = frame.view.project(item.bounds)?;
        let ink = match item.paint {
            Paint::Text { run, .. } => {
                let run = scene.runs.get(run).ok_or(PaintError::MissingRun)?;
                text::ink(frame, run, bounds, 1.)
            }
            Paint::StretchedText { run, stretch, .. } => {
                let run = scene.runs.get(run).ok_or(PaintError::MissingRun)?;
                text::ink(frame, run, bounds, stretch)
            }
            Paint::Shadow { curve, shadow } => {
                let shape = shadow.cast(curve, bounds, frame.view.scale);
                shape.rect.inflate(shape.reach(), shape.reach())
            }
            _ => bounds,
        };
        if let Some(visible) = visible_box(clip, ink) {
            area = Some(area.map_or(visible, |area| area.union(visible)));
        }
    }
    Ok(area)
}
