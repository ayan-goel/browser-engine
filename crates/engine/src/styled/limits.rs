//! Used sizes under min and max. Formatters ask here so a cyclic
//! percentage has one meaning in every intrinsic pass.
use super::*;
use crate::css::Bounds;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Phase {
    Place,
    /// One atomic pass collects both bounds and reads minima separately.
    Intrinsic,
    Minimum,
    Preferred,
}

impl Phase {
    pub fn new(flow: &Flow<'_>, probe: Option<table::Probe>) -> Self {
        match probe {
            Some(table::Probe::Min) => Self::Minimum,
            Some(table::Probe::Max) => Self::Preferred,
            None if flow.atomic.probe.is_some() => Self::Intrinsic,
            None => Self::Place,
        }
    }

    pub fn width_range(self, style: &Computed, containing: f64) -> Bounds {
        style.width_range((self == Self::Place).then_some(containing))
    }

    pub fn fit(self, style: &Computed, block: &Block, size: (f64, f64)) -> (f64, f64) {
        (
            self.width_range(style, block.width).fit(size.0),
            style.height_range(block.width, block.height).fit(size.1),
        )
    }

    /// The width of a replaced box in this pass, whose size is known.
    pub fn replaced(self, style: &Computed, width: f64) -> f64 {
        if self == Self::Minimum {
            replaced_minimum(style, width)
        } else {
            width
        }
    }
}

/// CSS Sizing 3 §5.2.2 compresses replaced boxes whose width or maximum is a
/// percentage. Otherwise the natural image width would widen the very
/// container that the percentage is meant to follow.
pub(super) fn replaced_minimum(style: &Computed, width: f64) -> f64 {
    let range = style.width_range(None);
    if style.percent_max_width() {
        range.min
    } else if style.width().needs_basis() {
        // A percentage counts as zero here, so clamp() keeps its floor.
        range.fit(style.content_width(Some(0.)).unwrap_or(0.))
    } else {
        width
    }
}

/// CSS 2.2 §10.4 for a replaced box with two auto dimensions. Scale both
/// axes together until a limit on the other axis has to win.
pub(super) fn ratio((w, h): (f64, f64), wide: Bounds, tall: Bounds) -> (f64, f64) {
    let at_width = |used: f64| (used, tall.fit(used * h / w));
    let at_height = |used: f64| (wide.fit(used * w / h), used);
    match (w > wide.max, w < wide.min, h > tall.max, h < tall.min) {
        (true, _, true, _) if wide.max / w > tall.max / h => at_height(tall.max),
        (_, true, _, true) if wide.min / w <= tall.min / h => at_height(tall.min),
        (true, ..) => at_width(wide.max),
        (_, true, ..) => at_width(wide.min),
        (_, _, true, _) => at_height(tall.max),
        (.., true) => at_height(tall.min),
        _ => (w, h),
    }
}

impl BoxStart {
    /// A table grows with its rows, so its own minimum is applied there.
    pub fn used_height(&self, natural: f64, parent: &Block, style: &Computed) -> f64 {
        if style.display.is_table_wrapper() {
            return natural;
        }
        style.height_range(parent.width, parent.height).fit(natural)
    }
}
