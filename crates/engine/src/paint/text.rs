use super::{Face, Font, FontError, Frame, PaintError, Painter, Rect};
use crate::layout::Run;

pub(super) fn faces() -> Result<[Face<'static>; 8], FontError> {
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
    ])
}

pub(super) fn index(font: Font) -> usize {
    usize::from(font.mono) * 4 + usize::from(font.italic) * 2 + usize::from(font.bold)
}

pub(super) struct Style {
    pub color: u32,
    pub stretch: f64,
    pub underline: bool,
    pub focused: bool,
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
        // The pinned faces' global ink bounds fit within two em of the
        // baseline. Leave a pixel for snapping and preserve italic overhang
        // without rasterizing every distant line on a scroll.
        let margin = 2. * size * style.stretch.max(1.) + 1.;
        if bounds.y + bounds.height + margin < clip.y
            || bounds.y - margin > clip.y + clip.height
            || bounds.x + bounds.width + margin < clip.x
            || bounds.x - margin > clip.x + clip.width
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
        let mask = self.masks.get(key, size, &run.text, || {
            Ok(face.rasterize_cached(key, &mut self.shapes, &run.text, size, &mut *cancelled)?)
        })?;
        // Distribute extra leading equally above ascent and below descent.
        // Always snap ties upward numerically. Rounding away from zero would
        // move a half-pixel baseline two rows as it scrolls past the origin.
        let snap = |v: f64| (v + 0.5).floor();
        let baseline = snap(bounds.y + (bounds.height + metrics.ascent - metrics.descent) * 0.5);
        if style.focused {
            frame.fill(clip.intersect(bounds), 0x0069ff40);
        }
        if style.stretch == 1. {
            frame.mask(clip, mask, snap(bounds.x), baseline, style.color);
        } else {
            frame.stretch_mask(clip, mask, (snap(bounds.x), baseline), &style, cancelled)?;
        }
        if style.underline {
            let line = Rect {
                y: baseline + (size / 12.).round().max(1.),
                height: (size / 18.).round().max(1.),
                ..bounds
            };
            frame.fill(clip.intersect(line), style.color);
        }
        Ok(())
    }
}
