//! Sizes and edges that attributes and controls set below author rules.
use super::*;

impl Dimensions {
    // Image attributes are presentational hints, so any author choice
    // wins. A fallback after the cascade would survive height:auto and
    // squash an image whose width was limited.
    pub fn hints(&mut self, attributes: &std::collections::BTreeMap<String, String>) {
        let hint = |name: &str| {
            Some(Value(Some(crate::css::ua::dimension(
                attributes.get(name)?,
            )?)))
        };
        self.width = hint("width").unwrap_or(self.width);
        self.height = hint("height").unwrap_or(self.height);
    }

    /// Margins in pixels above and below, and at both sides.
    pub fn space(&mut self, block: Option<f64>, inline: Option<f64>) {
        for (sides, gap) in [([0, 2], block), ([1, 3], inline)] {
            if let Some(px) = gap {
                for side in sides {
                    self.margin[side] = Value(Size::Length(Measure::Px(px)));
                }
            }
        }
    }

    /// Default padding in pixels above and below, and at both sides.
    pub fn cushion(&mut self, [block, inline]: [f64; 2]) {
        for (side, px) in self.padding.iter_mut().zip([block, inline, block, inline]) {
            *side = Value(Size::Length(Measure::Px(px)));
        }
    }

    /// Default margins in pixels, clockwise from the top.
    pub fn surround(&mut self, margins: [f64; 4]) {
        for (side, px) in self.margin.iter_mut().zip(margins) {
            *side = Value(Size::Length(Measure::Px(px)));
        }
    }
}
