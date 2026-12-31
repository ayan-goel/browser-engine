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
    if style.hidden() || rect.width <= 0. || rect.height <= 0. {
        return;
    }
    let curve = style.curve(rect);
    let color = style.background;
    if let Some(stack) = style.stencil() {
        // The color shows only where the picture has ink. Until it arrives
        // nothing does, since a solid block would stand for a small icon.
        surface(scene, rect, 0, link);
        layered(scene, rect, style, stack.at, link);
        return;
    }
    // Preserve an inert hit above earlier links even on a transparent
    // positioned surface. A gradient already supplies that hit region.
    if color & 255 != 0
        || (style.positioned()
            || style.sticky()
            || style.relative()
            || style.clips_block()
            || style.block_transform().is_some()
            || link.is_some())
            && !style.pictured()
    {
        let paint = match curve {
            None => Paint::Fill { color },
            Some(curve) => Paint::Rounded { curve, color },
        };
        scene.items.push(Item {
            bounds: rect,
            clip: None,
            link,
            paint,
        });
    }
    layered(
        scene,
        rect,
        style,
        style.backdrop().and_then(|s| s.at),
        link,
    );
    if let Some(line) = style.gradient() {
        let paint = match curve {
            None => Paint::Gradient(line),
            Some(curve) => Paint::RoundedGradient { curve, line },
        };
        scene.items.push(Item {
            bounds: rect,
            clip: None,
            link,
            paint,
        });
    }
}

fn layered(
    scene: &mut Scene,
    bounds: Rect,
    style: &Computed,
    first: Option<u32>,
    link: Option<usize>,
) {
    let Some(first) = first else { return };
    let border = style.border_width;
    scene.items.push(Item {
        bounds,
        clip: None,
        link,
        paint: Paint::Backdrop {
            first,
            curve: style
                .curve(bounds)
                .unwrap_or(crate::layout::Curve::new(0., 0.)),
            scale: 1.,
            border: [border.top, border.right, border.bottom, border.left]
                .map(|n| n.round().clamp(0., 255.) as u8),
        },
    });
}

/// Clip what a box holds to its padding edge. Blocks in ordinary flow scroll
/// as well and clip in their own port. Everything else clips here, once its
/// border box is final and before its own decoration joins the scene.
pub(in crate::styled) fn confine(scene: &mut Scene, first: usize, rect: Rect, style: &Computed) {
    if style.overflow() == crate::css::Overflow::Visible || style.clips_block() {
        return;
    }
    let border = style.border_width;
    let port = Rect {
        x: rect.x + border.left,
        y: rect.y + border.top,
        width: (rect.width - border.left - border.right).max(0.),
        height: (rect.height - border.top - border.bottom).max(0.),
    };
    for item in &mut scene.items[first..] {
        item.clip = Some(item.clip.map_or(port, |clip| clip.intersect(port)));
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
    confine(scene, first, rect, style);
    // A linked table, independent or transformed block owns gaps around
    // its children. Plain inline links can rely on the text hits alone.
    if !style.positioned()
        && !style.sticky()
        && !style.relative()
        && style.block_transform().is_none()
        && style.background & 255 == 0
        && !style.pictured()
        && style.stencil().is_none()
        && style.curve(rect).is_none()
        && b == crate::css::Edges::all(0.)
        && style.shadows().is_empty()
        && (link.is_none()
            || (style.float() == Float::None
                && !style.display.independent()
                && !style.display.is_table()
                && style.padding() == crate::css::Edges::all(Length::Px(0.))))
    {
        return;
    }
    surround(scene, first, rect, style, b, link);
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
    confine(scene, first, rect, style);
    surround(scene, first, rect, style, b, link);
}

fn surround(
    scene: &mut Scene,
    first: usize,
    rect: Rect,
    style: &Computed,
    b: crate::css::Edges<f64>,
    link: Option<usize>,
) {
    // A hidden box keeps its geometry. Its visible descendants still paint.
    if style.hidden() {
        return;
    }
    let bottom = rect.y + rect.height;
    // Auto block heights and sliced inline widths become final on close.
    // Keep each decoration below its descendants but above earlier siblings.
    let end = scene.items.len();
    for &shadow in style.shadows().iter().rev() {
        scene.items.push(Item {
            bounds: rect,
            clip: None,
            link: None,
            paint: Paint::Shadow {
                curve: style
                    .curve(rect)
                    .unwrap_or(crate::layout::Curve::new(0., 0.)),
                shadow,
            },
        });
    }
    background(scene, rect, style, link);
    let colors = style.border_colors();
    let curve = style.curve(rect);
    if let Some(curve) = curve
        && b.top > 0.
        && b == crate::css::Edges::all(b.top)
        && colors == crate::css::Edges::all(colors.top)
    {
        let thickness = crate::layout::Curve::new(b.top / rect.width, b.top / rect.height);
        scene.items.push(Item {
            bounds: rect,
            clip: None,
            link,
            paint: Paint::Rim {
                curve,
                thickness,
                color: colors.top,
            },
        });
        scene.items[first..].rotate_left(end - first);
        return;
    }
    let edges = [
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
    ];
    for (edge, color) in
        edges
            .into_iter()
            .zip([colors.top, colors.bottom, colors.left, colors.right])
    {
        if edge.width <= 0. || edge.height <= 0. {
            continue;
        }
        if let Some(curve) = curve {
            scene.items.push(Item {
                bounds: rect,
                clip: Some(edge),
                link,
                paint: Paint::Rounded { curve, color },
            });
        } else {
            fill(scene, edge, color, link);
        }
    }
    scene.items[first..].rotate_left(end - first);
}
