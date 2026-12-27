use super::*;
use crate::css::TextAlign;
use inline::{Part, Span};

pub(super) struct Alignment {
    pub align: TextAlign,
    pub width: f64,
}

impl Alignment {
    fn offset(self, available: f64) -> f64 {
        // An oversized line keeps its leading edge reachable. The same
        // origin drives continuations, images, static points and hit areas.
        let spare = (available - self.width).max(0.);
        match self.align {
            TextAlign::Start | TextAlign::Left => 0.,
            TextAlign::Center => spare / 2.,
            TextAlign::Right | TextAlign::End => spare,
        }
    }
}

pub(super) struct Fragment<'a> {
    edge: InlineBox<'a>,
    x: f64,
    first: usize,
    continuation: bool,
}

impl Fragment<'_> {
    /// Height of the box and the distance of its center below the line's.
    pub fn extent(&self) -> (f64, f64) {
        (self.edge.style.line_height, self.edge.style.shift())
    }

    fn paint(&self, flow: &mut Flow<'_>, right: f64, height: f64, last: bool, ruby_row: bool) {
        let edge = self.edge;
        let style = edge.style;
        let mut border = style.border_width;
        let inset = edge.inset();
        if self.continuation {
            border.left = 0.;
        }
        if !last {
            border.right = 0.;
        }
        let line_height = if ruby_row {
            style.font.size
        } else {
            style.line_height
        };
        // Ruby rows place their own text and never move a box.
        let shift = if ruby_row { 0. } else { style.shift() };
        let rect = Rect {
            x: self.x,
            y: flow.block.y + (height - line_height) / 2. + shift - inset.top,
            width: right - self.x,
            height: line_height + inset.top + inset.bottom,
        };
        if !self.continuation {
            edge.locate(&mut flow.scene, rect.y);
        }
        flow.scene.height = flow.scene.height.max(rect.y + rect.height);
        boxes::decorate(&mut flow.scene, self.first, rect, style, border, edge.link);
        group::close(&mut flow.scene, self.first, style);
    }
}

pub(super) fn emit<'a>(
    flow: &mut Flow<'_>,
    line: &mut Vec<Span<'a>>,
    active: &mut Vec<Fragment<'a>>,
    forced: Option<f64>,
    marker: Option<marker::Outside>,
    font: Font,
    alignment: Alignment,
) {
    let mut height = forced.unwrap_or_default().max(flow.block.line_height);
    flow.block.gap();
    // Quirk: without text, neither the block nor an inline box around the
    // graphics adds its line height.
    let bare = line.iter().any(Span::bare) && line.iter().all(|s| s.bare() || s.empty());
    if bare {
        height = 0.;
    }
    let (height, up, down) = raise::measure(line, active, height, bare);
    let extra = line
        .iter()
        .filter_map(|span| match &span.part {
            Part::Ruby(column) => Some(column.extra(height)),
            _ => None,
        })
        .fold(0., f64::max);
    let mut seats = seat::line(line, height, font);
    // Ruby and atomic ascents reserve the same space above this line.
    // Sum only the independent descent below the baseline.
    seats.above = seats.above.max(extra).max(up);
    seats.below = seats.below.max(down);
    let seat::Line {
        above,
        below,
        baseline,
        ..
    } = seats;
    let (left, available) = if flow.floats.is_some() {
        // Keep float placement independent of alignment, including the
        // painted advance of hanging spaces across a lower obstruction.
        flow.line_interval(line.iter().map(|s| s.width).sum(), above + height + below)
    } else {
        (flow.block.x, flow.block.width)
    };
    let x = left + alignment.offset(available);
    for fragment in active.iter_mut() {
        fragment.first = flow.scene.items.len();
        fragment.x = x;
        fragment.continuation = true;
    }
    flow.block.y += above;
    let baseline = flow.block.y + baseline;
    if let Some(outside) = marker {
        outside.align(&mut flow.scene, flow.block.y, height);
    }
    paint(flow, line, active, x, height, Some(seats));
    flow.atomic.first_baseline.get_or_insert(baseline);
    flow.atomic.baseline = Some(baseline);
    flow.block.y += height + below;
}

pub(super) fn paint<'a>(
    flow: &mut Flow<'_>,
    line: &mut Vec<Span<'a>>,
    active: &mut Vec<Fragment<'a>>,
    mut x: f64,
    height: f64,
    seats: Option<seat::Line>,
) {
    // Ruby rows contain text only and never advance the outer line.
    let ruby_row = seats.is_none();
    let seats = seats.unwrap_or_default();
    for span in line.drain(..) {
        let effect = match &span.part {
            Part::Text(_, style) | Part::Tabs(_, style) => style.effect(),
            Part::Marker(_, style) => Some(style.marker_effect()),
            _ => None,
        };
        match span.part {
            Part::Start(edge) => active.push(Fragment {
                edge,
                x: x + edge.margin().left,
                first: flow.scene.items.len(),
                continuation: false,
            }),
            Part::Origin { id, link, inline } => {
                flow.scene
                    .placement
                    .origins_mut()
                    .push(crate::layout::Origin {
                        region: None,
                        id,
                        link,
                        x: if inline { x } else { flow.block.x },
                        y: if inline {
                            flow.block.y
                        } else {
                            flow.block.y + height
                        },
                    });
            }
            Part::Indent => {}
            Part::End => {
                let fragment = active.pop().expect("inline visits are paired");
                let right = x + span.width - fragment.edge.margin().right;
                fragment.paint(flow, right, height, true, ruby_row);
            }
            // Hidden text holds its advance. Search, copying and accessibility
            // read scene runs, so leaving it out hides it from them as well.
            Part::Text(_, style) | Part::Tabs(_, style) | Part::Marker(_, style)
                if style.hidden => {}
            Part::Text(text, style) | Part::Tabs(text, style) | Part::Marker(text, style) => {
                let shift = if ruby_row { 0. } else { style.shift() };
                let run = Run {
                    text,
                    x,
                    y: flow.block.y + (height - style.line_height) / 2. + shift,
                    width: span.width,
                    height: style.line_height,
                    font: style.font,
                    link: style.link(),
                    effect: effect.map(Box::new),
                };
                let scene = &mut flow.scene;
                scene.items.push(Item {
                    bounds: run.bounds(),
                    clip: None,
                    link: style.link(),
                    paint: Paint::Text {
                        run: scene.runs.len(),
                        color: Some(style.color),
                        underline: style.underline,
                    },
                });
                scene.runs.push(run);
            }
            Part::Image(image) => {
                let metrics = image.metrics(seats.font);
                let bottom = metrics.top(seats) + metrics.ascent + metrics.descent;
                image.place(flow, x, bottom);
            }
            Part::Atomic(metrics) => {
                let top = flow.block.y + metrics.top(seats);
                flow.atomic.place(&mut flow.scene, x, top)
            }
            Part::Ruby(column) => column.place(flow, x, span.width, height),
        }
        x += span.width;
    }
    // Close inner fragments first. Each outer decoration then moves in
    // front of the nested items in the list, so playback paints it beneath.
    for fragment in active.iter().rev() {
        fragment.paint(flow, x, height, false, ruby_row);
    }
}
