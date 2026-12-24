use super::*;
use crate::css::ListStyleType;
use std::{collections::BTreeMap, num::NonZeroUsize};

type Attributes = BTreeMap<String, String>;

pub(super) struct Counter {
    next: i64,
    ordered: bool,
}

fn integer(attributes: &Attributes, key: &str) -> Option<i64> {
    // A signed 32-bit start plus every node in a document still fits i64.
    // Invalid or out-of-range attributes leave automatic numbering intact.
    attributes
        .get(key)?
        .trim_ascii()
        .parse::<i32>()
        .ok()
        .map(i64::from)
}

impl Counter {
    pub fn reset(name: &str, attributes: &Attributes) -> Self {
        let ordered = name == "ol";
        let start = if ordered {
            integer(attributes, "start")
        } else {
            None
        };
        Self {
            next: start.unwrap_or(1),
            ordered,
        }
    }

    pub fn advance(
        current: &mut Option<Self>,
        name: &str,
        attributes: &Attributes,
        pending: &mut Vec<Visit<'_>>,
        siblings_end: usize,
    ) -> i64 {
        let counter = current.get_or_insert_with(|| {
            // A new implicit counter covers the item's descendants and
            // following siblings. Schedule its end below those siblings
            // once per group, before any deeper visits can obscure it.
            pending.insert(siblings_end, Visit::RestoreCounter(None));
            Self {
                next: 1,
                ordered: false,
            }
        });
        if counter.ordered
            && name == "li"
            && let Some(value) = integer(attributes, "value")
        {
            counter.next = value;
        }
        let value = counter.next;
        counter.next += 1;
        value
    }
}

pub(super) fn number(
    display: Display,
    name: &str,
    attributes: &Attributes,
    current: &mut Option<Counter>,
    pending: &mut Vec<Visit<'_>>,
    siblings_end: usize,
) -> Option<i64> {
    if display != Display::Contents && matches!(name, "ol" | "ul") {
        let saved = current.replace(Counter::reset(name, attributes));
        pending.push(Visit::RestoreCounter(saved));
    }
    display
        .is_list_item()
        .then(|| Counter::advance(current, name, attributes, pending, siblings_end))
}

fn label(style: &Computed, ordinal: i64, suffix: &str) -> Option<String> {
    match style.list_style_type {
        ListStyleType::None => None,
        ListStyleType::Disc => Some(format!("•{suffix}")),
        ListStyleType::Decimal => Some(format!("{ordinal}.{suffix}")),
    }
}

pub(super) fn inside(edge: InlineBox<'_>, ordinal: i64) -> Option<inline::Span<'_>> {
    // CSS Lists gives the marker preformatted whitespace. Its suffix is
    // measured and hittable even on an empty item. Keep the run separate
    // so neither collapsing nor shaping can merge it into authored text.
    let text = label(edge.style, ordinal, " ")?;
    let mut style = Inline::new(edge.style, edge.link);
    style.underline = false;
    Some(inline::Span {
        part: inline::Part::Marker(text, style),
        width: 0.,
    })
}

// A one-based item position leaves zero for an absent marker. That
// keeps the optional marker in one word in every suspended line builder.
pub(super) struct Outside(NonZeroUsize);

pub(super) fn emit(
    flow: &mut Flow<'_>,
    left: f64,
    style: &Computed,
    link: Option<usize>,
    ordinal: i64,
) -> Option<Outside> {
    if style.hidden() {
        return None;
    }
    let text = label(style, ordinal, "")?;
    // The gap is outside the border. Keep it out of both the hit region
    // and line breaking so the content column survives multi-digit labels.
    let width = style.text_width(&text, flow.measure);
    let run = Run {
        text,
        font: style.font,
        x: left - style.font.size / 2. - width,
        y: flow.block.y,
        width,
        height: style.line_height,
        link,
        effect: style.owned_effect(),
    };
    let scene = &mut flow.scene;
    scene.items.push(Item {
        bounds: run.bounds(),
        clip: None,
        link,
        paint: Paint::Text {
            run: scene.runs.len(),
            color: Some(style.color),
            underline: false,
        },
    });
    scene.runs.push(run);
    NonZeroUsize::new(scene.items.len()).map(Outside)
}

pub(super) fn align(scene: &mut Scene, marker: Outside, height: f64, above: f64) {
    // The first line can be taller than its block's strut. Correct both
    // paint and hit geometry before decorations can reorder the items.
    let item = &mut scene.items[marker.0.get() - 1];
    let Paint::Text { run, .. } = item.paint else {
        unreachable!("marker is text")
    };
    item.bounds.y += above + (height - item.bounds.height) / 2.;
    scene.runs[run].y = item.bounds.y;
}
