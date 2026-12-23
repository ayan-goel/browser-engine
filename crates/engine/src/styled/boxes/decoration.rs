use super::*;

pub(in crate::styled) fn decorate(
    scene: &mut Scene,
    first: usize,
    rect: Rect,
    style: &Computed,
    b: crate::css::Edges<f64>,
    link: Option<usize>,
) {
    // The principal box of a linked table or flow root owns gaps around
    // its children. Plain inline links can rely on the text hits alone.
    if style.background & 255 == 0
        && b == crate::css::Edges::all(0.)
        && (link.is_none()
            || (!style.display.is_flow_root()
                && !style.display.is_grid()
                && !style.display.is_table()
                && style.padding() == crate::css::Edges::all(Length::Px(0.))))
    {
        return;
    }
    paint(scene, first, rect, style, b, link);
}

pub(in crate::styled) fn paint(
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
    fill(scene, rect, style.background, link);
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
