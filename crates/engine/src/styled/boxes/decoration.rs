use super::*;

pub(in crate::styled) fn fill(scene: &mut Scene, bounds: Rect, color: u32, link: Option<usize>) {
    if color & 255 != 0 || link.is_some() {
        surface(scene, bounds, color, link);
    }
}

fn surface(scene: &mut Scene, bounds: Rect, color: u32, link: Option<usize>) {
    if bounds.width > 0. && bounds.height > 0. {
        scene.items.push(Item {
            bounds,
            clip: None,
            link,
            paint: Paint::Fill { color },
        });
    }
}

pub(in crate::styled) fn background(
    scene: &mut Scene,
    rect: Rect,
    style: &Computed,
    link: Option<usize>,
) {
    // A transparent scrollport or positioned box still covers earlier
    // links. Keep that surface stationary under its own descendants.
    if style.sticky()
        || style.positioned()
        || style.clips_block()
        || style.block_transform().is_some()
    {
        surface(scene, rect, style.background, link);
    } else {
        fill(scene, rect, style.background, link);
    }
    if let Some(gradient) = style.gradient()
        && rect.width > 0.
        && rect.height > 0.
    {
        scene.items.push(Item {
            bounds: rect,
            clip: None,
            link,
            paint: Paint::Gradient(gradient),
        });
    }
}

pub(in crate::styled) fn decorate(
    scene: &mut Scene,
    first: usize,
    rect: Rect,
    style: &Computed,
    b: crate::css::Edges<f64>,
    link: Option<usize>,
) {
    // A linked table, independent or transformed block owns gaps around
    // its children. Plain inline links can rely on the text hits alone.
    if !style.positioned()
        && !style.sticky()
        && style.block_transform().is_none()
        && style.background & 255 == 0
        && style.gradient().is_none()
        && b == crate::css::Edges::all(0.)
        && (link.is_none()
            || (style.float() == Float::None
                && !style.display.independent()
                && !style.display.is_table()
                && style.padding() == crate::css::Edges::all(Length::Px(0.))))
    {
        return;
    }
    paint_edges(scene, first, rect, style, b, link);
}

// Independent items can require a hit surface even when an ordinary
// block with the same style would paint only its descendants.
pub(in crate::styled) fn paint_edges(
    scene: &mut Scene,
    first: usize,
    rect: Rect,
    style: &Computed,
    b: crate::css::Edges<f64>,
    link: Option<usize>,
) {
    let bottom = rect.y + rect.height;
    // Auto block heights and sliced inline widths become final on close.
    // Keep each decoration below its descendants but above earlier siblings.
    let end = scene.items.len();
    background(scene, rect, style, link);
    for edge in [
        Rect {
            height: b.top,
            ..rect
        },
        Rect {
            y: bottom - b.bottom,
            height: b.bottom,
            ..rect
        },
        Rect {
            width: b.left,
            y: rect.y + b.top,
            height: rect.height - b.top - b.bottom,
            ..rect
        },
        Rect {
            x: rect.x + rect.width - b.right,
            width: b.right,
            y: rect.y + b.top,
            height: rect.height - b.top - b.bottom,
        },
    ] {
        fill(scene, edge, style.border_color, link);
    }
    scene.items[first..].rotate_left(end - first);
}
