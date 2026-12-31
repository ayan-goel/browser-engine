//! Which pictures one band of a page needs.
use super::Images;

impl Images {
    /// Every picture an item in these rows paints, in paint order.
    pub fn visible(&self, scene: &crate::layout::Scene, rows: std::ops::Range<f64>) -> Vec<usize> {
        use crate::layout::Paint;
        let mut found = Vec::new();
        let mut layers = |first: u32| {
            for layer in &self.layers[first as usize..] {
                if let crate::css::Fill::Picture(index) = layer.fill {
                    found.push(index);
                }
                if layer.more == 0 {
                    break;
                }
            }
        };
        if let Some(first) = scene.canvas().and_then(|canvas| canvas.backdrop) {
            layers(first);
        }
        let mut direct = Vec::new();
        for item in &scene.items {
            let area = item.visible();
            if area.width <= 0. || area.y >= rows.end || area.y + area.height <= rows.start {
                continue;
            }
            match item.paint {
                Paint::Image { index } => direct.push(index),
                Paint::FittedImage { index, .. } => direct.push(index as usize),
                Paint::Backdrop { first, .. } => layers(first),
                _ => {}
            }
        }
        found.extend(direct);
        found
    }
}
