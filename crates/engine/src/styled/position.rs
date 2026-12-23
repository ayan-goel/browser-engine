//! Automatic insets. Format each positioned subtree once for sizing and
//! once at its used width. A nested box becomes a new job, never a call
//! back into layout while its parent is still being formatted.
use super::*;
use crate::layout::Origin;

pub(super) fn capture(scene: &mut Scene, block: &Block, id: NodeId, link: Option<usize>) {
    scene.placement.origins_mut().push(Origin {
        id,
        link,
        x: block.x,
        y: block.next_y(),
    });
}

#[derive(Clone, Copy)]
struct Containing {
    x: f64,
    width: f64,
    fixed: bool,
}

pub(super) fn place<'a>(
    input: &'a Input<'a>,
    tables: &'a table::Tables<'a>,
    sizes: &mut atomic::Sizes,
    scene: &mut Scene,
    width: f64,
) {
    let viewport = Containing {
        x: 0.,
        width,
        fixed: false,
    };
    let order = &input.plan.as_ref().expect("source positions").positioned;
    let mut pending = Vec::new();
    let schedule = |scene: &mut Scene, parent: Containing, pending: &mut Vec<_>| {
        // A table header can arrive out of order. Visit positioned siblings
        // in source order, with each parent's own descendants above it.
        let mut points = std::mem::take(&mut scene.placement).into_origins();
        points.sort_unstable_by_key(|point| order[&point.id]);
        pending.extend(points.into_iter().rev().map(|point| (point, parent)));
    };
    schedule(scene, viewport, &mut pending);
    let mut ranges = Vec::new();
    while let Some((point, parent)) = pending.pop() {
        let style = &input.styles[&point.id];
        let fixed = style.position.fixed();
        let basis = if fixed { viewport } else { parent };
        let edge = InlineBox {
            style,
            basis: basis.width,
            link: point.link,
            anchor: None,
        };
        let mut block = Block::viewport(basis.width);
        block.x = point.x;
        block.y = point.y;
        let format = |block, measuring: bool, used_width, sizes: &mut atomic::Sizes| {
            let mut flow = Flow::new(block, input.measure);
            flow.atomic.probe = measuring.then(atomic::Probe::default);
            let visits = vec![Visit::Positioned(point.id, point.link, used_width)];
            walk(input, flow, tables, sizes, input.root, visits, None).0
        };
        // Even a definite width can contain flex, grid or atomic content
        // whose intrinsic bounds are needed before final placement.
        format(Block::viewport(0.), true, None, sizes);
        let available = basis.x + basis.width - point.x - edge.left() - edge.right();
        let inner = if let Some(table) = tables.get(point.id) {
            table.widths(basis.width).0
        } else {
            style
                .content_width(Some(basis.width))
                .unwrap_or_else(|| sizes.boxes.get(&point.id).map_or(0., |w| w.fit(available)))
        };
        let mut child = format(block, false, Some(inner), sizes);
        let inset = edge.inset();
        let border = style.border_width;
        let containing = Containing {
            x: point.x + edge.margin().left + border.left,
            width: inner + (inset.left - border.left) + (inset.right - border.right),
            fixed: fixed || parent.fixed,
        };
        schedule(&mut child.scene, containing, &mut pending);
        let first = scene.items.len();
        let height = scene.height;
        atomic::append(scene, child.scene, 0., 0.);
        if containing.fixed {
            // Fixed descendants paint in the viewport even if all ordinary
            // content has scrolled away. They never extend the scroll range.
            scene.height = height;
            if first < scene.items.len() {
                ranges.push(first..scene.items.len());
            }
        }
    }
    // INVARIANT: All origins, including nested ones, have left the scene
    // before replay. Only nonempty ranges need storage after layout.
    if !ranges.is_empty() {
        scene.placement = crate::layout::Placement::Fixed(ranges);
    }
}
