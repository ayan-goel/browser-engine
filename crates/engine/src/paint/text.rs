use super::{Face, Font, FontError, Frame, PaintError, Painter, Rect};
use crate::{
    font::Spacing,
    layout::{Lines, Run, Stroke},
};

pub(super) fn faces() -> Result<[Face<'static>; 12], FontError> {
    Ok([
        Face::bundled()?,
        Face::parse(include_bytes!("../font/fixture/LiberationSerif-Bold.ttf"))?,
        Face::parse(include_bytes!("../font/fixture/LiberationSerif-Italic.ttf"))?,
        Face::parse(include_bytes!(
            "../font/fixture/LiberationSerif-BoldItalic.ttf"
        ))?,
        Face::parse(include_bytes!("../font/fixture/LiberationMono-Regular.ttf"))?,
        Face::parse(include_bytes!("../font/fixture/LiberationMono-Bold.ttf"))?,
        Face::parse(include_bytes!("../font/fixture/LiberationMono-Italic.ttf"))?,
        Face::parse(include_bytes!(
            "../font/fixture/LiberationMono-BoldItalic.ttf"
        ))?,
        Face::parse(include_bytes!("../font/fixture/LiberationSans-Regular.ttf"))?,
        Face::parse(include_bytes!("../font/fixture/LiberationSans-Bold.ttf"))?,
        Face::parse(include_bytes!("../font/fixture/LiberationSans-Italic.ttf"))?,
        Face::parse(include_bytes!(
            "../font/fixture/LiberationSans-BoldItalic.ttf"
        ))?,
    ])
}

pub(super) fn index(font: Font) -> usize {
    use crate::layout::Typeface;
    let base = match font.face {
        Typeface::Serif => 0,
        Typeface::Mono => 4,
        Typeface::Sans => 8,
    };
    base + usize::from(font.italic) * 2 + usize::from(font.bold)
}

pub(super) struct Style {
    pub color: u32,
    pub stretch: f64,
    pub underline: bool,
    pub focused: bool,
}

fn spacing(frame: &Frame, run: &Run) -> Spacing {
    run.effect
        .as_ref()
        .map_or_else(Spacing::default, |e| e.spacing.scaled(frame.view.scale))
}

/// How far ink can leave its line box on each side and above or below.
fn reach(frame: &Frame, run: &Run, stretch: f64) -> (f64, f64) {
    let size = run.font.size * frame.view.scale;
    // The pinned faces' global ink bounds fit within two em of the
    // baseline. Leave a pixel for snapping and preserve italic overhang
    // without rasterizing every distant line on a scroll.
    let margin = 2. * size * stretch.max(1.) + 1.;
    let spacing = spacing(frame, run);
    // Negative tracking can place ink on either side of its box. Reserve
    // the largest possible retreat before skipping the run.
    let retreat = if spacing.letter < 0. || spacing.word < 0. {
        let step = spacing.letter.min(0.) + spacing.word.min(0.);
        -step * run.rendered().chars().count() as f64 * stretch
    } else {
        0.
    };
    (margin + retreat, margin)
}

/// Every pixel that a run in this projected box can touch.
pub(super) fn ink(frame: &Frame, run: &Run, bounds: Rect, stretch: f64) -> Rect {
    let (across, margin) = reach(frame, run, stretch);
    bounds.inflate(across, margin)
}

impl Painter {
    pub(super) fn draw_text(
        &mut self,
        frame: &mut Frame,
        run: &Run,
        bounds: Rect,
        clip: Rect,
        style: Style,
        cancelled: &mut dyn FnMut() -> bool,
    ) -> Result<(), PaintError> {
        if run.font.size == 0. {
            return Ok(());
        }
        let size = run.font.size * frame.view.scale;
        let (across, margin) = reach(frame, run, style.stretch);
        if bounds.y + bounds.height + margin < clip.y
            || bounds.y - margin > clip.y + clip.height
            || bounds.x + bounds.width + across < clip.x
            || bounds.x - across > clip.x + clip.width
        {
            return Ok(());
        }
        let key = index(run.font);
        let face = &self.faces[key];
        if style.stretch != 1. {
            // Both physical axes must pass the existing font-size limit.
            face.metrics(size * style.stretch)?;
        }
        let metrics = face.metrics(size)?;
        let spacing = spacing(frame, run);
        let shapes = &mut self.shapes;
        let mask = if run.effect.is_some() {
            let text = run.rendered();
            self.masks.spaced(key, size, spacing, &text, || {
                Ok(face.rasterize_spaced(key, shapes, &text, size, spacing, &mut *cancelled)?)
            })?
        } else {
            self.masks.get(key, size, &run.text, || {
                Ok(face.rasterize_cached(key, shapes, &run.text, size, &mut *cancelled)?)
            })?
        };
        // Distribute extra leading equally above ascent and below descent.
        // Always snap ties upward numerically. Rounding away from zero would
        // move a half-pixel baseline two rows as it scrolls past the origin.
        let snap = |v: f64| (v + 0.5).floor();
        let baseline = snap(bounds.y + (bounds.height + metrics.ascent - metrics.descent) * 0.5);
        if style.focused {
            frame.fill(clip.intersect(bounds), 0x0069ff40);
        }
        // An underline and an overline lie beneath the letters, and a line
        // through them on top. A stroke is at least one device pixel and at
        // most one em, so all of them stay within the reach checked above.
        let scale = frame.view.scale;
        let thickness = |stroke: Stroke| {
            stroke.thickness.map_or((size / 18.).round(), |css| {
                (f64::from(css) * scale).round().min(size)
            })
        };
        let lines = run.effect.as_ref().map_or(Lines::NONE, |e| e.lines);
        let rule = |frame: &mut Frame, stroke: Stroke, y: f64, height: f64| {
            let line = Rect {
                y,
                height,
                ..bounds
            };
            frame.fill(clip.intersect(line), stroke.color.unwrap_or(style.color));
        };
        if style.underline {
            let height = thickness(lines.under).max(1.);
            let y = baseline + (size / 12.).round().max(1.);
            rule(frame, lines.under, y, height);
        }
        if let Some(stroke) = lines.over {
            let height = thickness(stroke).max(1.);
            rule(
                frame,
                stroke,
                snap(baseline - metrics.ascent) - height,
                height,
            );
        }
        if style.stretch == 1. {
            frame.mask(clip, mask, snap(bounds.x), baseline, style.color);
        } else {
            frame.stretch_mask(clip, mask, (snap(bounds.x), baseline), &style, cancelled)?;
        }
        if let Some(stroke) = lines.through {
            let height = thickness(stroke).max(1.);
            let y = snap(baseline - metrics.ascent / 3. - height / 2.);
            rule(frame, stroke, y, height);
        }
        Ok(())
    }
}
