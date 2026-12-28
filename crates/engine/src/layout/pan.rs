//! Horizontal movement of one newly laid-out page before paint and hit testing.
use super::{Paint, Placement, Scene};

impl Scene {
    /// Project this fresh scene once. Width and displacement count frame
    /// pixels, so a dense or fractional-scale viewport can reach its last column.
    pub fn pan_horizontal(&mut self, width: u16, scale: f64, requested: u32) -> u32 {
        let mut right = 0.0_f64;
        for (index, item) in self.items.iter().enumerate() {
            // Off-screen shadows and viewport-fixed UI cannot be reached by
            // scrolling. Count only the visible part of nested scrollports.
            if item.paint.inert() || self.fixed_at(index) {
                continue;
            }
            let visible = item.visible();
            if visible.width > 0. && visible.height > 0. {
                right = right.max(visible.x + visible.width);
            }
        }
        let limit = ((right * scale).ceil() as u32).saturating_sub(width.into());
        let amount = requested.min(limit);
        if amount == 0 {
            return limit;
        }
        let delta = f64::from(amount) / scale;
        if let Placement::Layers(layers) = &mut self.placement
            && let Some(canvas) = &mut layers.canvas
        {
            canvas.left -= delta;
        }
        for index in 0..self.items.len() {
            if self.fixed_at(index) {
                continue;
            }
            let item = &mut self.items[index];
            item.bounds.x -= delta;
            if let Some(clip) = &mut item.clip {
                clip.x -= delta;
            }
            if let Paint::Text { run, .. } | Paint::StretchedText { run, .. } = item.paint {
                self.runs[run].x -= delta;
            }
        }
        limit
    }
}
