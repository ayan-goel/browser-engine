use super::*;
use crate::layout::{Case, Effect, Lines};
use std::collections::BTreeMap;

mod label;
mod pending;
pub(super) use pending::Outside;

type Attributes = BTreeMap<String, String>;

pub(super) struct Counter {
    next: i64,
    // Minus one in a reversed list.
    step: i64,
    ordered: bool,
}

/// HTML elements that number their own items.
fn scopes(name: &str) -> bool {
    matches!(name, "ol" | "ul" | "dir" | "menu")
}

/// Items that a list numbers itself. A nested list counts its own, so each
/// node is visited for one list only.
pub(super) fn owned(doc: &Overlay<'_>, styles: &HashMap<NodeId, Computed>, list: NodeId) -> i64 {
    let children = |id| doc.get(id).map_or(&[][..], |node| &node.children);
    let mut stack = children(list).to_vec();
    let mut count = 0;
    while let Some(id) = stack.pop() {
        let Some(NodeKind::Element { name, .. }) = doc.get(id).map(|node| &node.kind) else {
            continue;
        };
        let Some(display) = styles.get(&id).map(|style| style.display) else {
            continue;
        };
        if display == Display::None {
            continue;
        }
        count += i64::from(display.is_list_item());
        if display == Display::Contents || !scopes(name) {
            stack.extend_from_slice(children(id));
        }
    }
    count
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
    fn reset(name: &str, attributes: &Attributes, owned: impl FnOnce() -> i64) -> Self {
        let ordered = name == "ol";
        let start = if ordered {
            integer(attributes, "start")
        } else {
            None
        };
        let reversed = ordered && attributes.contains_key("reversed");
        Self {
            next: start.unwrap_or_else(|| if reversed { owned() } else { 1 }),
            step: if reversed { -1 } else { 1 },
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
                step: 1,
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
        counter.next += counter.step;
        value
    }
}

pub(super) fn number(
    display: Display,
    (name, attributes): (&str, &Attributes),
    current: &mut Option<Counter>,
    pending: &mut Vec<Visit<'_>>,
    siblings_end: usize,
    owned: impl FnOnce() -> i64,
) -> Option<i64> {
    if display != Display::Contents && scopes(name) {
        let saved = current.replace(Counter::reset(name, attributes, owned));
        pending.push(Visit::RestoreCounter(saved));
    }
    display
        .is_list_item()
        .then(|| Counter::advance(current, name, attributes, pending, siblings_end))
}

fn label(style: &Computed, ordinal: i64, suffix: &str) -> Option<String> {
    label::text(style.list_style_type, ordinal, suffix)
}

/// The advance of a marker inside its item.
pub(super) fn advance(text: &str, style: &Inline<'_>, measure: Measure<'_>) -> f64 {
    let drawn = label::width(text, style.font.size);
    drawn.unwrap_or_else(|| style.marker_effect().measure(text, style.font, measure))
}

/// A marker is no part of the document's text, so search, copying and link
/// names skip it. It also takes no lines and, as the Standard's own marker
/// rule says, no change of case.
pub(super) fn effect(base: Option<&Effect>) -> Effect {
    Effect {
        case: Case::None,
        inside: false,
        generated: true,
        lines: Lines::default(),
        ..base.copied().unwrap_or_default()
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
    let effect = effect(style.text_effect());
    let width = effect.measure(&text, style.font, flow.measure);
    let run = Run {
        text,
        font: style.font,
        x: left - style.font.size / 2. - width,
        y: flow.block.y,
        width,
        height: style.line_height,
        link,
        effect: Some(Box::new(effect)),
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
    Outside::last(&scene.items)
}
