//! An independent flow root owns its unfinished lines until the outer
//! formatter knows both the soft break and the line's final baseline.
use super::*;
use crate::css::Sides;
use inline::{Part, Span};
use std::collections::VecDeque;
use std::mem;

mod intrinsic;
pub(super) use intrinsic::{Probe, Sizes, Widths};
mod placement;
#[cfg(test)]
mod placement_tests;
pub(super) use placement::append;

#[derive(Default)]
pub(super) struct State {
    pub probe: Option<Probe>,
    pub baseline: Option<f64>,
    pub first_baseline: Option<f64>,
    ready: VecDeque<Scene>,
}

#[derive(Clone, Copy)]
pub(super) struct Metrics {
    pub minimum: f64,
    pub ascent: f64,
    pub descent: f64,
}

enum Kind<'a> {
    Root(NodeId, InlineBox<'a>),
    Table(f64, Sides),
}

pub(super) struct Suspended<'a> {
    kind: Kind<'a>,
    outer: &'a Computed,
    wraps: bool,
    lines: Lines<'a>,
    flow: Flow<'a>,
}

impl<'a> Suspended<'a> {
    pub fn open(
        id: NodeId,
        edge: InlineBox<'a>,
        outer: &'a Computed,
        wraps: bool,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'a>,
        sizes: &Sizes,
    ) -> Self {
        let style = edge.style;
        let sizing = flow.atomic.probe.is_some();
        let (width, height) = flow.block.dimensions(style, Phase::Place);
        let available = flow.block.width - edge.left() - edge.right();
        let width = if sizing {
            0.
        } else {
            width.unwrap_or_else(|| {
                let content = sizes.boxes[&id].fit(available);
                style.width_range(Some(flow.block.width)).fit(content)
            })
        };
        let mut block = Block::viewport(width);
        block.line_height = style.line_height;
        block.height = height;
        // Child coordinates start at the content origin. No parent
        // separator, active edge, margin or marker may enter this context.
        let mut child = Flow::new(block, flow.measure);
        child.atomic.probe = sizing.then(Probe::default);
        Self {
            kind: Kind::Root(id, edge),
            outer,
            wraps,
            lines: mem::replace(lines, Lines::container(style)),
            flow: mem::replace(flow, child),
        }
    }

    pub fn table(
        (width, clear): (f64, Sides),
        outer: &'a Computed,
        wraps: bool,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'a>,
    ) -> Self {
        // Grid placement owns its own margins, decoration and captions.
        // Preserve the containing width for percentage and auto sizing.
        let child = Flow::new(Block::viewport(flow.block.width), flow.measure);
        Self {
            kind: Kind::Table(width, clear),
            outer,
            wraps,
            lines: mem::take(lines),
            flow: mem::replace(flow, child),
        }
    }

    pub fn close(
        self,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'a>,
        sizes: &mut Sizes,
        side: Float,
    ) -> &'a Computed {
        lines.finish(flow, None);
        let mut child = mem::replace(flow, self.flow);
        *lines = self.lines;
        child.contain_floats();
        let (id, edge) = match self.kind {
            Kind::Root(id, edge) => (id, edge),
            Kind::Table(width, clear) => {
                child.block.gap();
                let total = child.block.y;
                if side != Float::None {
                    flow.place_float((side, clear), width, total, child.scene);
                    return self.outer;
                }
                let ascent = child.atomic.first_baseline.unwrap_or(total);
                flow.atomic.ready.push_back(child.scene);
                lines.atomic(
                    Metrics {
                        minimum: 0.,
                        ascent,
                        descent: total - ascent,
                    },
                    width,
                    self.wraps,
                    flow,
                );
                return self.outer;
            }
        };
        let (width, metrics) = if let Some(probe) = child.atomic.probe {
            sizes.boxes.insert(id, probe.widths);
            let widths = probe.widths.outer(edge);
            (
                widths.preferred,
                Metrics {
                    minimum: widths.minimum,
                    ascent: 0.,
                    descent: 0.,
                },
            )
        } else {
            child.block.gap();
            if side != Float::None
                && edge.style.display.is_list_item()
                && edge.style.list_style_type != crate::css::ListStyleType::None
            {
                child.block.y = child.block.y.max(edge.style.line_height);
            }
            let inner = child
                .block
                .height
                .unwrap_or_else(|| {
                    edge.style
                        .height_range(edge.basis, flow.block.height)
                        .fit(child.block.y)
                })
                .max(0.);
            let inset = edge.inset();
            let margin = edge.margin();
            let rect = Rect {
                x: margin.left,
                y: margin.top,
                width: inset.left + child.block.width + inset.right,
                height: inset.top + inner + inset.bottom,
            };
            let total = margin.top + rect.height + margin.bottom;
            // CSS2 §10.8.1 uses the bottom margin edge only in the
            // absence of an in-flow line, even for fixed-height overflow.
            let ascent = child
                .atomic
                .baseline
                .map_or(total, |y| margin.top + inset.top + y);
            let mut scene = Scene::default();
            edge.locate(&mut scene, rect.y);
            boxes::decorate(
                &mut scene,
                0,
                rect,
                edge.style,
                edge.style.border_width,
                edge.link,
            );
            scene.height = rect.y + rect.height;
            child.scene.height = child.scene.height.max(child.block.y);
            placement::append(&mut scene, child.scene, edge.left(), margin.top + inset.top);
            group::close(&mut scene, 0, edge.style);
            if side != Float::None {
                let place = (side, edge.style.clears());
                flow.place_float(place, margin.left + rect.width + margin.right, total, scene);
                return self.outer;
            }
            flow.atomic.ready.push_back(scene);
            (
                margin.left + rect.width + margin.right,
                Metrics {
                    minimum: 0.,
                    ascent,
                    descent: total - ascent,
                },
            )
        };
        lines.atomic(metrics, width, self.wraps, flow);
        self.outer
    }
}

// The painter centers the pinned hhea ascent and descent in the strut.
// Keep ordinary inline centering intact and grow each side independently
// when an atomic margin box extends beyond the existing line.
pub(super) fn align(line: &[Span<'_>], height: f64, font: Font) -> (f64, f64, f64) {
    let (ascent, descent) = font.extents();
    let baseline = (height + (ascent - descent)) / 2.;
    let mut above: f64 = 0.;
    let mut below: f64 = 0.;
    for span in line {
        match span.part {
            Part::Atomic(metrics) => {
                above = above.max(metrics.ascent - baseline);
                below = below.max(metrics.descent - (height - baseline));
            }
            Part::Image(image) if image.atomic() => above = above.max(image.height() - baseline),
            _ => {}
        }
    }
    (above, below, baseline)
}
