//! Where an unbreakable box sits on its line: a picture, a control or a box
//! with lines of its own.
use super::*;
use crate::css::VerticalAlign::{self, *};
use inline::{Part, Span};

/// What a box is held by. The line's edges are known only once every other
/// box on it has been measured.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
    Baseline,
    Top,
    Bottom,
}

#[derive(Clone, Copy)]
pub(super) struct Metrics {
    pub minimum: f64,
    /// Distances from the baseline to both margin edges.
    pub ascent: f64,
    pub descent: f64,
    pub hold: Hold,
}

/// A line around its strut. `above` and `below` are the room that boxes
/// need outside of it, and `baseline` is measured from its top.
#[derive(Clone, Copy, Default)]
pub(super) struct Line {
    pub above: f64,
    pub below: f64,
    pub height: f64,
    pub baseline: f64,
    /// Font of the surrounding text, which some alignments refer to.
    pub font: Font,
}

impl Metrics {
    pub fn new(ascent: f64, descent: f64) -> Self {
        Self {
            minimum: 0.,
            ascent,
            descent,
            hold: Hold::Baseline,
        }
    }

    /// Apply `vertical-align` against the text of the surrounding line.
    pub fn aligned(self, style: &Computed, font: Font) -> Self {
        let total = self.ascent + self.descent;
        let (above, below) = font.extents();
        let ascent = match style.vertical_align() {
            Baseline => match style.raise() {
                Length::Percent(n) => self.ascent + n / 100. * style.line_height,
                Length::Px(n) => self.ascent + n,
                _ => self.ascent,
            },
            Middle => (total + font.x_height()) / 2.,
            Sub => self.ascent - font.size / 5.,
            Super => self.ascent + font.size / 3.,
            TextTop => above,
            TextBottom => total - below,
            VerticalAlign::Top | VerticalAlign::Bottom => self.ascent,
        };
        Self {
            minimum: self.minimum,
            ascent,
            descent: total - ascent,
            hold: match style.vertical_align() {
                VerticalAlign::Top => Hold::Top,
                VerticalAlign::Bottom => Hold::Bottom,
                _ => Hold::Baseline,
            },
        }
    }

    /// Distance from the top of the strut to the top of this box.
    pub fn top(self, line: Line) -> f64 {
        match self.hold {
            Hold::Baseline => line.baseline - self.ascent,
            Hold::Top => -line.above,
            Hold::Bottom => line.height + line.below - self.ascent - self.descent,
        }
    }
}

impl Span<'_> {
    fn metrics(&self, font: Font) -> Option<Metrics> {
        match self.part {
            Part::Atomic(metrics) => Some(metrics),
            Part::Image(image) => Some(image.metrics(font)),
            _ => None,
        }
    }
}

// The painter centers the pinned hhea ascent and descent in the strut.
// Keep ordinary inline centering intact and grow each side independently
// when a margin box extends beyond the existing line.
pub(super) fn line(spans: &[Span<'_>], height: f64, font: Font) -> Line {
    let (ascent, descent) = font.extents();
    let mut line = Line {
        above: 0.,
        below: 0.,
        height,
        baseline: (height + (ascent - descent)) / 2.,
        font,
    };
    let mut held = false;
    for metrics in spans.iter().filter_map(|span| span.metrics(font)) {
        if metrics.hold == Hold::Baseline {
            line.above = line.above.max(metrics.ascent - line.baseline);
            let below = metrics.descent - (height - line.baseline);
            line.below = line.below.max(below);
        } else {
            held = true;
        }
    }
    if held {
        line.hold(spans);
    }
    line
}

impl Line {
    // CSS 2.2 §10.8.1 leaves open where a taller line grows. Browsers add
    // the space on the side that the box does not touch.
    fn hold(&mut self, spans: &[Span<'_>]) {
        for metrics in spans.iter().filter_map(|span| span.metrics(self.font)) {
            let total = metrics.ascent + metrics.descent;
            let missing = (total - self.above - self.height - self.below).max(0.);
            match metrics.hold {
                Hold::Top => self.below += missing,
                Hold::Bottom => self.above += missing,
                Hold::Baseline => {}
            }
        }
    }
}
