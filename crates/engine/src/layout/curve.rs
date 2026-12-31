use super::{Paint, Rect};
use std::ops::Range;

/// Normalized axes of a uniform elliptical corner after overlap reduction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curve([f32; 2]);

impl Curve {
    pub(crate) fn new(x: f64, y: f64) -> Self {
        Self([x as f32, y as f32])
    }

    pub(crate) fn axes(self, r: Rect) -> [f64; 2] {
        [
            f64::from(self.0[0]) * r.width,
            f64::from(self.0[1]) * r.height,
        ]
    }
}

pub(crate) fn interval(rect: Rect, [rx, ry]: [f64; 2], y: f64) -> Range<f64> {
    if y < rect.y || y >= rect.y + rect.height || rect.width <= 0. {
        return 0.0..0.0;
    }
    let d = (y - rect.y).min(rect.y + rect.height - y);
    let inset = if rx > 0. && ry > d {
        let t = (ry - d) / ry;
        rx * (1. - (1. - t * t).max(0.).sqrt())
    } else {
        0.
    };
    rect.x + inset..rect.x + rect.width - inset
}

impl Paint {
    /// Neither covers an earlier hit nor takes one.
    pub fn inert(self) -> bool {
        matches!(
            self,
            Self::Shadow { .. } | Self::Group { .. } | Self::GroupEnd | Self::Stratum { .. }
        )
    }

    pub fn curved(self) -> bool {
        matches!(
            self,
            Self::Rounded { .. } | Self::RoundedGradient { .. } | Self::Rim { .. }
        )
    }

    /// Use the same scanline boundary for CPU pixels, continuous hits and
    /// rectangular wire regions. A ring can leave an empty interval inside.
    pub fn spans(self, rect: Rect, y: f64) -> [Range<f64>; 2] {
        let empty = 0.0..0.0;
        match self {
            Self::Rounded { curve, .. } | Self::RoundedGradient { curve, .. } => {
                [interval(rect, curve.axes(rect), y), empty]
            }
            Self::Rim {
                curve, thickness, ..
            } => {
                let [rx, ry] = curve.axes(rect);
                let outer = interval(rect, [rx, ry], y);
                let [dx, dy] = thickness.axes(rect);
                let inner = Rect {
                    x: rect.x + dx,
                    y: rect.y + dy,
                    width: rect.width - 2. * dx,
                    height: rect.height - 2. * dy,
                };
                let hole = interval(inner, [rx - dx, ry - dy], y);
                if hole.is_empty() || outer.is_empty() {
                    [outer, empty]
                } else {
                    [
                        outer.start..hole.start.min(outer.end),
                        hole.end.max(outer.start)..outer.end,
                    ]
                }
            }
            _ => [rect.x..rect.x + rect.width, empty],
        }
    }
}
