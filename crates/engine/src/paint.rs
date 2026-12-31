//! CPU replay of trusted fixture display lists into opaque RGBA8.
#![forbid(unsafe_code)]

mod frame;
mod group;
mod masks;
mod measurement;
mod text;

#[cfg(test)]
mod canvas_tests;
#[cfg(test)]
mod line_tests;
#[cfg(test)]
mod replay_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod text_tests;
#[cfg(test)]
mod viewport_tests;

use crate::font::{Font as Face, FontError, Shapes};
use crate::image::Images;
use crate::layout::{Font, Paint, Rect, Scene};
use frame::Frame;
use group::Groups;
use masks::Masks;

#[derive(Clone, Copy, Debug)]
pub struct View {
    /// Physical pixel dimensions.
    pub width: usize,
    pub height: usize,
    /// Reader zoom multiplied by the display backing scale.
    pub scale: f64,
    /// Document offset in CSS pixels.
    pub scroll: f64,
    pub focus: Option<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PaintError {
    InvalidView,
    InvalidGeometry,
    MissingImage,
    MissingRun,
    Limit,
    Font(FontError),
    Cancelled,
}

impl From<FontError> for PaintError {
    fn from(error: FontError) -> Self {
        match error {
            FontError::Cancelled => Self::Cancelled,
            _ => Self::Font(error),
        }
    }
}

impl std::fmt::Display for PaintError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Unable to paint document ({self:?}).")
    }
}

impl std::error::Error for PaintError {}

/// Retains run text in memory. Drop with its owning document.
pub struct Painter {
    faces: [Face<'static>; 12],
    masks: Masks,
    shapes: Shapes,
}

impl Painter {
    pub fn new() -> Result<Self, PaintError> {
        Ok(Self {
            faces: text::faces()?,
            masks: Masks::default(),
            shapes: Shapes::default(),
        })
    }

    /// The caller must pair the scene with its own document's image store.
    pub fn render(
        &mut self,
        scene: &Scene,
        images: &Images,
        view: View,
    ) -> Result<Vec<u8>, PaintError> {
        self.render_with_cancel(scene, images, view, || false)
    }

    /// Cancellation discards the entire frame, including after the last item.
    pub fn render_with_cancel(
        &mut self,
        scene: &Scene,
        images: &Images,
        view: View,
        cancelled: impl FnMut() -> bool,
    ) -> Result<Vec<u8>, PaintError> {
        self.paint(scene, images, view, 0, cancelled)
    }

    /// Paint the view's rows starting at a document pixel row. Adjacent
    /// windows join exactly, which subtracting a scroll offset from each
    /// coordinate before rounding cannot promise.
    pub fn render_window(
        &mut self,
        scene: &Scene,
        images: &Images,
        view: View,
        top: usize,
    ) -> Result<Vec<u8>, PaintError> {
        self.paint(scene, images, view, top, || false)
    }

    fn paint(
        &mut self,
        scene: &Scene,
        images: &Images,
        view: View,
        top: usize,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Vec<u8>, PaintError> {
        if cancelled() {
            return Err(PaintError::Cancelled);
        }
        let mut frame = Frame::new(view, top)?;
        if let Some(canvas) = scene.canvas() {
            frame.canvas(canvas, images, &mut cancelled)?;
        }
        let mut groups = Groups::default();
        let mut next = 0;
        for (index, item) in scene.items.iter().enumerate() {
            // A group without ink in this window skips all of its items.
            if index < next {
                continue;
            }
            if cancelled() {
                return Err(PaintError::Cancelled);
            }
            match item.paint {
                Paint::Group { alpha } => {
                    next = groups.begin(&mut frame, scene, (index, alpha), view.scroll)?;
                    continue;
                }
                Paint::GroupEnd => {
                    groups.end(&mut frame)?;
                    continue;
                }
                _ => {}
            }
            // Clips and ink must use the same coordinate space. The band
            // offset still slices the projected surface after rounding.
            frame.view.scroll = scene.item_scroll(index, view.scroll);
            let Some(clip) = frame.clip(item.clip)? else {
                continue;
            };
            let bounds = frame.view.project(item.bounds)?;
            let focused = || item.link.is_some() && item.link == view.focus;
            match item.paint {
                Paint::Group { .. } | Paint::GroupEnd => unreachable!("handled above"),
                Paint::Stratum { .. } => {}
                Paint::Text { run, underline, .. }
                | Paint::StretchedText { run, underline, .. } => {
                    let run = scene.runs.get(run).ok_or(PaintError::MissingRun)?;
                    let (color, stretch) = match item.paint {
                        Paint::Text { color, .. } => (color, 1.),
                        Paint::StretchedText { color, stretch, .. } => (Some(color), stretch),
                        _ => unreachable!("text item"),
                    };
                    let default = if item.link.is_some() {
                        0x0000eeff
                    } else {
                        0x202124ff
                    };
                    let style = text::Style {
                        color: color.unwrap_or(default),
                        stretch,
                        underline,
                        focused: focused(),
                    };
                    self.draw_text(&mut frame, run, bounds, clip, style, &mut cancelled)?;
                }
                Paint::Rounded { .. } | Paint::RoundedGradient { .. } | Paint::Rim { .. } => {
                    if let Some(visible) = visible_box(clip, bounds) {
                        frame.rounded(visible, bounds, item.paint, &mut cancelled)?;
                    }
                }
                Paint::Shadow { curve, shadow } => {
                    frame.shadow(clip, bounds, (curve, shadow), &mut cancelled)?;
                }
                Paint::Backdrop { first, .. } => {
                    if let Some(visible) = visible_box(clip, bounds) {
                        frame.backdrops(visible, bounds, item.paint, first, images)?;
                    }
                }
                Paint::Gradient(line) => {
                    if let Some(visible) = visible_box(clip, bounds) {
                        frame.gradient(visible, bounds, line, &mut cancelled)?;
                    }
                }
                Paint::Fill { color } => {
                    if let Some(visible) = visible_box(clip, bounds) {
                        frame.fill(visible, color);
                    }
                }
                Paint::Blank { .. } => {
                    if focused()
                        && let Some(visible) = visible_box(clip, bounds)
                    {
                        frame.ring(visible, bounds);
                    }
                }
                Paint::Image { .. } | Paint::FittedImage { .. } => {
                    let Some(visible) = visible_box(clip, bounds) else {
                        continue;
                    };
                    frame.picture(item, visible, bounds, images)?;
                    if focused() {
                        frame.ring(visible, bounds);
                    }
                }
            }
        }
        if cancelled() {
            return Err(PaintError::Cancelled);
        }
        Ok(frame.pixels)
    }
}

// Only fills and images stay inside their boxes. Text clips its actual ink.
// After projection has validated both axes, two row comparisons can spare
// distant boxes a full intersection on long vertical scrolls.
fn visible_box(clip: Rect, bounds: Rect) -> Option<Rect> {
    if bounds.y >= clip.y + clip.height || bounds.y + bounds.height <= clip.y {
        return None;
    }
    let visible = clip.intersect(bounds);
    (visible.width > 0. && visible.height > 0.).then_some(visible)
}
