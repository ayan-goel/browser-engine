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
    stamp(
        flow,
        bounds,
        edge,
        16.,
        &[
            [5, 0, 6, 2],
            [2, 2, 3, 1],
            [11, 2, 3, 1],
            [2, 3, 1, 2],
            [13, 3, 1, 2],
            [0, 5, 2, 6],
            [14, 5, 2, 6],
            [2, 11, 1, 2],
            [13, 11, 1, 2],
            [2, 13, 3, 1],
            [11, 13, 3, 1],
            [5, 14, 6, 2],
        ],
    );
    if checked {
        stamp(
            flow,
            bounds,
            edge,
            16.,
            &[
                [6, 4, 4, 1],
                [5, 5, 6, 1],
                [4, 6, 8, 4],
                [5, 10, 6, 1],
                [6, 11, 4, 1],
            ],
        );
    }
}
