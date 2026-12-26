//! Lines drawn along a run, and the font measures that place them.
use super::Font;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stroke {
    /// Absent uses the color of the run.
    pub color: Option<u32>,
    /// CSS pixels. Absent follows the size of the run.
    pub thickness: Option<f32>,
}

/// A plain underline needs none of this, since the item already flags it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lines {
    pub under: Stroke,
    pub over: Option<Stroke>,
    pub through: Option<Stroke>,
}

impl Lines {
    pub(crate) const NONE: Self = {
        let under = Stroke {
            color: None,
            thickness: None,
        };
        Self {
            under,
            over: None,
            through: None,
        }
    };

    /// Follow the vertical scale of a transformed run.
    pub(crate) fn scale(&mut self, scale: f64) {
        let strokes = [&mut self.under].into_iter();
        for stroke in strokes.chain(&mut self.over).chain(&mut self.through) {
            if let Some(thickness) = &mut stroke.thickness {
                *thickness = (f64::from(*thickness) * scale) as f32;
            }
        }
    }
}

impl Font {
    /// Ascent and descent in pixels, from the pinned faces' hhea tables.
    /// Every weight and slant of a family shares them.
    pub(crate) fn extents(self) -> (f64, f64) {
        let (ascent, descent) = if self.mono {
            (1705., 615.)
        } else {
            (1825., 443.)
        };
        (self.size * (ascent / 2048.), self.size * (descent / 2048.))
    }

    /// Height of a line that sets none. Browsers round each part of it.
    pub(crate) fn line(self) -> f64 {
        let (ascent, descent) = self.extents();
        let gap = if self.mono { 0. } else { 87. / 2048. };
        // Every element asks, and `round` is a slow function in the sandbox.
        let round = |n: f64| (n + 0.5).floor();
        round(ascent) + round(descent) + round(self.size * gap)
    }

    /// Height of a lowercase x in the pinned regular faces.
    pub(crate) fn x_height(self) -> f64 {
        self.size * (if self.mono { 1082. } else { 940. } / 2048.)
    }
}
