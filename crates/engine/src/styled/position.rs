//! Merge finished in-flow layers with independent jobs in stacking order.
//! Format each independent subtree once for sizing and
//! once at its used width. A nested box becomes a new job, never a call
//! back into layout while its parent is still being formatted.
use super::*;
use crate::layout::{Origin, Placement};

mod containing;
use containing::Containing;
pub(super) use containing::{clip, distance, stretch};

pub(super) fn capture(scene: &mut Scene, block: &Block, id: NodeId, link: Option<usize>) {
    scene.placement.origins_mut().push(Origin {
        region: None,
        id,
        link,
        x: block.x,
        y: block.next_y(),
    });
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
    let viewport = Containing::viewport(width);
    let order = &input.plan.as_ref().expect("source positions").positioned;
    let mut pending = Vec::new();
    let schedule = |points: Vec<Origin>,
                    parent: Containing,
                    pending: &mut Vec<_>,
                    headers: &[sticky::Layer]| {
        // Sort only new siblings. The LIFO walk keeps each subtree together
        // and uses source order to break ties even after table movement.
        let first = pending.len();
        pending.extend(points.into_iter().map(|point| (Job::Point(point), parent)));
        pending.extend((0..headers.len()).map(|index| (Job::Header(index), parent)));
        pending[first..].sort_unstable_by_key(|(job, _)| {
            let id = match job {
                Job::Point(point) => point.id,
                Job::Header(index) => headers[*index].id,
            };
            // A level below zero is laid out like level zero, after the boxes
            // around it, and then moves beneath their content.
            std::cmp::Reverse((input.styles[&id].stack_level().max(0), order[&id]))
        });
    };
    schedule(
        std::mem::take(&mut scene.placement).into_origins(),
        viewport,
        &mut pending,
        &layers,
    );
    let mut ranges = Vec::new();
    let mut sticky = Vec::new();
    let mut strata = stack::Strata::new(input, order, scene);
    while let Some((job, parent)) = pending.pop() {
        let point = match job {
            Job::Point(point) => point,
            Job::Header(index) => {
                let layer = &mut layers[index];
                let own = input.styles[&layer.id].opacity();
                layer.fade(own * group::around(input, layer.id));
                let style = &input.styles[&layer.id];
                let top = if style.sticky() { style.top() } else { None };
                let first = scene.items.len();
                layer.place(scene, top, &mut sticky);
                strata.collect(scene, first);
                schedule(std::mem::take(&mut layer.points), parent, &mut pending, &[]);
                continue;
            }
        };
        let style = &input.styles[&point.id];
        let fixed = style.position.fixed();
        let basis = if fixed {
            viewport
        } else {
            parent.nearest(&point)
        };
        let offsets = basis.insets(style);
        let edge = InlineBox {
            style,
            basis: basis.width,
            link: point.link,
            anchor: None,
        };
        let mut block = Block::viewport(basis.width);
        block.height = basis.height;
        // Lay out at a local vertical origin. Bottom placement needs
        // the actual outer height, which is unknown until children close.
        let format = |block, measuring: bool, used_width, sizes: &mut atomic::Sizes| {
            let mut flow = Flow::new(block, input.measure);
            flow.atomic.probe = measuring.then(atomic::Probe::default);
            let visits = vec![Visit::Positioned(point.id, point.link, used_width)];
            walk(input, flow, tables, sizes, input.root, visits, None).0
        };
        // Even a definite width can contain flex, grid or atomic content
        // whose intrinsic bounds are needed before final placement.
        format(Block::viewport(0.), true, None, sizes);
        let left = offsets.left.unwrap_or_else(|| {
            if offsets.right.is_some() {
                0.
            } else {
                point.x - basis.x
            }
        });
        let room =
            (basis.width - left - offsets.right.unwrap_or_default() - edge.left() - edge.right())
                .max(0.);
        let inner = if let Some(table) = tables.get(point.id) {
            table.widths(basis.width).0
        } else {
            let replaced = matches!(input.doc.get(point.id).map(|n| &n.kind),
                Some(NodeKind::Element { name, .. }) if picture::replaced(name));
            let width = style.content_width(Some(basis.width)).unwrap_or_else(|| {
                if replaced {
                    // The picture alone knows, from its own size and the
                    // height it is given here. Edges it touches do not
                    // stretch it.
                    let mut own = Block::viewport(basis.width);
                    own.height = basis.height;
                    let shown = format(own, false, None, sizes).scene;
                    let ends = shown.items.iter().map(|i| i.bounds.x + i.bounds.width);
                    let width = ends.fold(0., f64::max);
                    return (width - edge.left() - edge.right() + edge.margin().right).max(0.);
                }
                if offsets.left.is_some() && offsets.right.is_some() {
                    room
                } else {
                    sizes.boxes.get(&point.id).map_or(0., |w| w.fit(room))
                }
            });
            style.width_range(Some(basis.width)).fit(width)
        };
        block.x = basis.x
            + match (offsets.left, offsets.right) {
                (None, Some(right)) => basis.width - right - inner - edge.left() - edge.right(),
                _ => left,
            };
        let margins = style.margin();
        if offsets.left.is_some() && offsets.right.is_some() {
            block.x += containing::auto_space(room - inner, margins.left, margins.right);
        }
        let inset = edge.inset();
        let border = style.border_width;
        let margin = edge.margin();
        // A move shifts the finished box, so nothing around it notices and
        // everything placed inside it follows.
        let transform = style.placed_transform();
        block.x += transform.map_or(0., |t| t.x.shift(inner + inset.left + inset.right));
        let x = block.x;
        let mut child = format(block, false, Some(inner), sizes);
        if let Some(transform) = transform.filter(|t| t.scales()) {
            let rect = Rect {
                x: x + margin.left,
                y: margin.top,
                width: inner + inset.left + inset.right,
                height: child.block.y - margin.top,
            };
            transform::scale(&mut child.scene, rect, *transform);
        }
        let y = if let Some(top) = offsets.top {
            let space = basis
                .height
                .zip(offsets.bottom)
                .map_or(0., |(height, bottom)| {
                    let room = height - top - bottom - child.block.y - margin.bottom;
                    containing::auto_space(room, margins.top, margins.bottom)
                });
            basis.y + top + space
        } else if let (Some(h), Some(bottom)) = (basis.height, offsets.bottom) {
            basis.y + h - bottom - child.block.y - margin.bottom
        } else {
            point.y
        };
        let height = child.block.y - margin.top;
        let y = y + transform.map_or(0., |t| t.y.shift(height));
        // Pending positions leave the scene before append. Give them
        // the same displacement as the visible runs and anchors.
        if let Placement::Pending(points) = &mut child.scene.placement {
            for origin in points {
                origin.translate(0., y);
            }
        }
        let padding = Rect {
            x: x + margin.left + border.left,
            y: y + margin.top + border.top,
            width: inner + (inset.left - border.left) + (inset.right - border.right),
            height: (child.block.y - margin.top - border.top - border.bottom).max(0.),
        };
        let containing = basis.child(edge, padding, fixed);
        schedule(
            std::mem::take(&mut child.scene.placement).into_origins(),
            containing,
            &mut pending,
            &[],
        );
        let first = scene.items.len();
        let height = scene.height;
        atomic::append(scene, child.scene, 0., y);
        if let Some(clip) = basis.clip {
            containing::clip(scene, first, height, clip);
        }
        group::wrap(&mut scene.items, first, group::around(input, point.id));
        let painted = first..scene.items.len();
        let mut start = first;
        if !painted.is_empty() && (style.stack_level() < 0 || !containing.fixed) {
            let moved = (&mut ranges, &mut sticky);
            if style.stack_level() < 0 {
                let whole = basis.height.unwrap_or(height);
                start = beneath(&scene.items[..first], &basis, whole);
                strata.insert(scene, first, start, moved);
            } else {
                strata.settle(scene, first, point.id, moved);
            }
        }
        if containing.fixed {
            // Fixed descendants paint in the viewport even if all ordinary
            // content has scrolled away. They never extend the scroll range.
            scene.height = height;
            if !painted.is_empty() {
                // Replay walks the ranges in paint order.
                let turn = ranges.partition_point(|range| range.start < start);
                ranges.insert(turn, start..start + painted.len());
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

/// Where a layer below its surroundings goes: on top of the backgrounds of
/// the boxes around it and under everything they hold. `height` is that of
/// the whole page where nothing smaller contains the layer, or a bar across
/// the top of the page would count as its background.
fn beneath(items: &[Item], basis: &Containing, height: f64) -> usize {
    let covers = |item: &&Item| {
        let (b, slack) = (item.bounds, 0.5);
        matches!(
            item.paint,
            Paint::Fill { .. }
                | Paint::Rounded { .. }
                | Paint::Gradient(_)
                | Paint::RoundedGradient { .. }
                | Paint::Backdrop { .. }
                | Paint::Rim { .. }
        ) && b.x <= basis.x + slack
            && b.y <= basis.y + slack
            && b.x + b.width >= basis.x + basis.width - slack
            && b.y + b.height >= basis.y + height - slack
    };
    let last = items.iter().rposition(|item| covers(&item));
    last.map_or(0, |at| at + 1)
}
