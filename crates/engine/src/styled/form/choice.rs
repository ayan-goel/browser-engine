//! A choice between options, shown closed or as a short list.
use super::*;

// The closed box keeps this much room for its arrow.
const ARROW: f64 = 16.;

// Only two references, so that a span on a line stays small.
#[derive(Clone, Copy)]
pub(in crate::styled) struct Choice<'a> {
    pub doc: &'a Overlay<'a>,
    pub select: &'a Node,
}

struct Entry {
    label: String,
    chosen: bool,
    disabled: bool,
}

impl<'a> Choice<'a> {
    /// Visible rows of a list, or zero for a closed choice.
    pub fn rows(self) -> u16 {
        let NodeKind::Element { attributes, .. } = &self.select.kind else {
            return 0;
        };
        Control::list_rows(attributes)
    }

    /// Options in order, also inside one level of groups.
    fn entries(self) -> impl Iterator<Item = Entry> + 'a {
        let mut stack: Vec<(NodeId, bool)> = Vec::new();
        stack.extend(self.select.children.iter().rev().map(|&id| (id, false)));
        std::iter::from_fn(move || {
            while let Some((id, off)) = stack.pop() {
                let Some(node) = self.doc.get(id) else {
                    continue;
                };
                let NodeKind::Element { name, attributes } = &node.kind else {
                    continue;
                };
                let disabled = off || attributes.contains_key("disabled");
                match name.as_str() {
                    "optgroup" => {
                        stack.extend(node.children.iter().rev().map(|&id| (id, disabled)));
                    }
                    "option" => {
                        let label = attributes.get("label").filter(|text| !text.is_empty());
                        return Some(Entry {
                            label: label.map_or_else(|| self.text(node), |text| caption(text)),
                            chosen: attributes.contains_key("selected"),
                            disabled,
                        });
                    }
                    _ => {}
                }
            }
            None
        })
    }

    fn text(self, option: &Node) -> String {
        let mut text = String::new();
        for &id in &option.children {
            if let Some(NodeKind::Text(part)) = self.doc.get(id).map(|node| &node.kind) {
                text.push_str(part);
            }
        }
        caption(&text)
    }

    /// HTML shows the last chosen option, else the first that can be chosen.
    fn shown(self) -> Option<String> {
        let (mut first, mut last) = (None, None);
        for entry in self.entries() {
            if entry.chosen {
                last = Some(entry.label);
            } else if first.is_none() && !entry.disabled {
                first = Some(entry.label);
            }
        }
        last.or(first)
    }

    pub fn intrinsic(self, style: &Computed, measure: Measure<'_>) -> (f64, f64) {
        let widest = self
            .entries()
            .map(|entry| style.text_width(&entry.label, measure))
            .fold(0., f64::max);
        let line = style.line_height.max(style.font.size);
        (widest + ARROW, line * f64::from(self.rows().max(1)))
    }

    pub fn paint(self, flow: &mut Flow<'_>, bounds: Rect, edge: InlineBox<'_>) {
        if self.rows() > 0 {
            return self.list(flow, bounds, edge);
        }
        let room = Rect {
            width: (bounds.width - ARROW).max(0.),
            ..bounds
        };
        if let Some(text) = self.shown() {
            let style = edge.style;
            line(flow, (room, room), edge, text, style.color);
        }
        // A mark of the control itself, which search and copying leave out.
        let mut small = edge.style.font;
        small.size *= 0.6;
        let mark = "▼";
        let width = (flow.measure)(mark, small);
        let run = Run {
            text: mark.into(),
            x: bounds.x + bounds.width - width - 2.,
            y: bounds.y + (bounds.height - edge.style.line_height) / 2.,
            width,
            height: edge.style.line_height,
            font: small,
            link: edge.link,
            effect: Some(Box::new(marker::effect(None))),
        };
        push(flow, run, bounds, edge.style.color);
    }

    fn list(self, flow: &mut Flow<'_>, bounds: Rect, edge: InlineBox<'_>) {
        let height = edge.style.line_height.max(edge.style.font.size);
        let mut row = Rect { height, ..bounds };
        // In a single-choice list a later selection clears every earlier
        // one, even if the later option lies below the visible rows.
        let multiple = matches!(&self.select.kind, NodeKind::Element { attributes, .. }
            if attributes.contains_key("multiple"));
        let last = (!multiple)
            .then(|| {
                self.entries()
                    .enumerate()
                    .filter_map(|(i, e)| e.chosen.then_some(i))
                    .last()
            })
            .flatten();
        for (i, entry) in self.entries().enumerate() {
            // Rows past the end of the box have no pixels to give.
            if row.y >= bounds.y + bounds.height || height <= 0. {
                break;
            }
            if entry.chosen && (multiple || Some(i) == last) {
                let end = (bounds.y + bounds.height - row.y).min(height);
                let shade = Rect { height: end, ..row };
                boxes::fill(&mut flow.scene, shade, 0xced4daff, edge.link);
            }
            let color = if entry.disabled {
                HINT
            } else {
                edge.style.color
            };
            line(flow, (row, bounds), edge, entry.label, color);
            row.y += height;
        }
    }
}

/// One line at the left of `row`, cut at `clip`.
fn line(
    flow: &mut Flow<'_>,
    (row, clip): (Rect, Rect),
    edge: InlineBox<'_>,
    text: String,
    color: u32,
) {
    if text.is_empty() || clip.width <= 0. {
        return;
    }
    let style = edge.style;
    let effect = style.owned_effect();
    let run = Run {
        width: style.text_width(&text, flow.measure),
        text,
        x: row.x,
        y: row.y + (row.height - style.line_height) / 2.,
        height: style.line_height,
        font: style.font,
        link: edge.link,
        effect,
    };
    push(flow, run, clip, color);
}

fn push(flow: &mut Flow<'_>, run: Run, clip: Rect, color: u32) {
    flow.scene.items.push(Item {
        bounds: run.bounds(),
        clip: Some(clip),
        link: run.link,
        paint: Paint::Text {
            run: flow.scene.runs.len(),
            color: Some(color),
            underline: false,
        },
    });
    flow.scene.runs.push(run);
}
