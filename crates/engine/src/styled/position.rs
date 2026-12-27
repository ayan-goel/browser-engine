//! Merge finished sticky layers with automatic-inset jobs in stacking order.
//! Format each independent subtree once for sizing and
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

enum Job {
    Point(Origin),
    Header(usize),
}

pub(super) fn place<'a>(
    input: &'a Input<'a>,
    tables: &'a table::Tables<'a>,
    sizes: &mut atomic::Sizes,
    scene: &mut Scene,
    width: f64,
    mut layers: Vec<sticky::Layer>,
) {
    let viewport = Containing {
        x: 0.,
        width,
        fixed: false,
    };
    let order = &input.plan.as_ref().expect("source positions").positioned;
    let mut pending = Vec::new();
    let schedule =
        |scene: &mut Scene, parent: Containing, pending: &mut Vec<_>, headers: &[sticky::Layer]| {
            // Sort only new siblings. The LIFO walk keeps each subtree together
            // and uses source order to break ties even after table movement.
            let first = pending.len();
            let points = std::mem::take(&mut scene.placement).into_origins();
            pending.extend(points.into_iter().map(|point| (Job::Point(point), parent)));
            pending.extend((0..headers.len()).map(|index| (Job::Header(index), parent)));
            pending[first..].sort_unstable_by_key(|(job, _)| {
                let id = match job {
                    Job::Point(point) => point.id,
                    Job::Header(index) => headers[*index].id,
                };
                std::cmp::Reverse((input.styles[&id].stack_level(), order[&id]))
            });
        };
    schedule(scene, viewport, &mut pending, &layers);
    let mut ranges = Vec::new();
    let mut sticky = Vec::new();
    while let Some((job, parent)) = pending.pop() {
        let point = match job {
            Job::Point(point) => point,
            Job::Header(index) => {
                let layer = &mut layers[index];
                let own = input.styles[&layer.id].opacity();
                layer.fade(own * group::around(input, layer.id));
                let style = &input.styles[&layer.id];
                let top = if style.sticky() { style.top() } else { None };
                layer.place(scene, top, &mut sticky);
                continue;
            }
        };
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
            let width = style
                .content_width(Some(basis.width))
                .unwrap_or_else(|| sizes.boxes.get(&point.id).map_or(0., |w| w.fit(available)));
            style.width_range(Some(basis.width)).fit(width)
        };
        let mut child = format(block, false, Some(inner), sizes);
        let inset = edge.inset();
        let border = style.border_width;
        let containing = Containing {
            x: point.x + edge.margin().left + border.left,
            width: inner + (inset.left - border.left) + (inset.right - border.right),
            fixed: fixed || parent.fixed,
        };
        schedule(&mut child.scene, containing, &mut pending, &[]);
        let first = scene.items.len();
        let height = scene.height;
        atomic::append(scene, child.scene, 0., 0.);
        group::wrap(&mut scene.items, first, group::around(input, point.id));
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
    if !sticky.is_empty() {
        scene.placement = crate::layout::Placement::Layers(Box::new(crate::layout::Layers {
            fixed: ranges,
            sticky,
            canvas: None,
        }));
    } else if !ranges.is_empty() {
        scene.placement = crate::layout::Placement::Fixed(ranges);
    }
}
