use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub struct Picture {
    pub index: usize,
    pub width: u32,
    pub height: u32,
}

impl Picture {
    pub(super) fn size(
        self,
        style: &Computed,
        attrs: &BTreeMap<String, String>,
        block: &Block,
    ) -> (f64, f64) {
        let attribute = |name: &str| attrs.get(name)?.trim().parse::<u32>().ok().map(f64::from);
        let width = boxes::px(style.width, block.width).or_else(|| attribute("width"));
        let height = match style.height {
            Length::Percent(_) => block.height.and_then(|h| boxes::px(style.height, h)),
            _ => boxes::px(style.height, 0.),
        }
        .or_else(|| attribute("height"));
        // The decoder only publishes nonempty images. Keep fractional
        // dimensions here so zoom and reflow never compound rounding.
        let intrinsic = (f64::from(self.width), f64::from(self.height));
        let ratio = intrinsic.0 / intrinsic.1;
        match (width, height) {
            (Some(w), Some(h)) => (w, h),
            (Some(w), None) => (w, w / ratio),
            (None, Some(h)) => (h * ratio, h),
            (None, None) => intrinsic,
        }
    }
}
