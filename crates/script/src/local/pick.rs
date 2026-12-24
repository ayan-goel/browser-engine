//! Find the element under a click without a second layout algorithm.
use super::page::layout;
use super::wire::Request;
use crate::dom::Dom;
use engine::css::Computed;
use engine::html::NodeId;
use engine::layout::{Paint, Rect};
use engine::paint::Painter;
use std::collections::HashMap;

fn inside(rect: Rect, x: f64, y: f64) -> bool {
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
}

/// Lay the page out once more with a unique color per element and read the
/// topmost color. The display list keeps no element handles, and adding
/// them would charge every ordinary page. The cost is one layout per click.
pub fn element(
    dom: &Dom,
    styles: &HashMap<NodeId, Computed>,
    request: Request,
    painter: &Painter,
    scroll: f64,
) -> Option<NodeId> {
    let mut ids = Vec::with_capacity(styles.len());
    let mut marked = HashMap::with_capacity(styles.len());
    for (&id, style) in styles {
        ids.push(id);
        // Start at one so opaque black, a likely literal, names nothing.
        let color = (ids.len() as u32) << 8 | 0xff;
        let mut style = style.clone();
        (style.color, style.background, style.border_color) = (color, color, color);
        marked.insert(id, style);
    }
    let width = f64::from(request.width) / f64::from(request.scale);
    let scene = layout(&dom.document, &marked, width, painter);
    let (x, y) = (f64::from(request.x), f64::from(request.y));
    for (index, item) in scene.items.iter().enumerate().rev() {
        if !inside(item.visible(), x, y + scene.item_scroll(index, scroll)) {
            continue;
        }
        let color = match item.paint {
            Paint::Fill { color }
            | Paint::Rounded { color, .. }
            | Paint::Rim { color, .. }
            | Paint::StretchedText { color, .. }
            | Paint::Text {
                color: Some(color), ..
            } => color,
            // The solid background of the same box lies directly beneath.
            _ => continue,
        };
        // Marks inside a control can use a fixed color. Skip any that is
        // out of range and take the control's own box instead.
        let found = (color & 0xff == 0xff)
            .then(|| (color >> 8).checked_sub(1))
            .flatten()
            .and_then(|at| ids.get(at as usize));
        if let Some(&id) = found {
            let disabled = matches!(dom.tag(id), Some("button" | "input"))
                && dom.attr(id, "disabled").is_some();
            return (!disabled).then_some(id);
        }
    }
    None
}
