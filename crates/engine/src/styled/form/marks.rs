use super::*;

// Use disjoint rectangles on a centered design grid. The number of
// display items stays fixed under resize and alpha never stacks at joins.
fn stamp(flow: &mut Flow<'_>, bounds: Rect, edge: InlineBox<'_>, grid: f64, strips: &[[u8; 4]]) {
    let side = bounds.width.min(bounds.height);
    let scale = side / grid;
    for &[x, y, w, h] in strips {
        let rect = Rect {
            x: bounds.x + (bounds.width - side) / 2. + f64::from(x) * scale,
            y: bounds.y + (bounds.height - side) / 2. + f64::from(y) * scale,
            width: f64::from(w) * scale,
            height: f64::from(h) * scale,
        };
        boxes::fill(&mut flow.scene, rect, edge.style.color, edge.link);
    }
}

pub(super) fn checkbox(flow: &mut Flow<'_>, bounds: Rect, edge: InlineBox<'_>, checked: bool) {
    if checked {
        stamp(
            flow,
            bounds,
            edge,
            14.,
            &[
                [2, 6, 2, 3],
                [4, 8, 2, 3],
                [6, 7, 2, 3],
                [8, 5, 2, 3],
                [10, 3, 2, 3],
            ],
        );
    }
}

pub(super) fn radio(flow: &mut Flow<'_>, bounds: Rect, edge: InlineBox<'_>, checked: bool) {
    let side = bounds.width.min(bounds.height);
    let circle = |share: f64| Rect {
        x: bounds.x + (bounds.width - side * share) / 2.,
        y: bounds.y + (bounds.height - side * share) / 2.,
        width: side * share,
        height: side * share,
    };
    let round = crate::layout::Curve::new(0.5, 0.5);
    let color = edge.style.color;
    let mut draw = |bounds, paint| {
        flow.scene.items.push(Item {
            bounds,
            clip: None,
            link: edge.link,
            paint,
        });
    };
    let thickness = crate::layout::Curve::new(1. / side, 1. / side);
    draw(
        circle(1.),
        Paint::Rim {
            curve: round,
            thickness,
            color,
        },
    );
    if checked {
        let curve = round;
        draw(circle(0.54), Paint::Rounded { curve, color });
    }
}
