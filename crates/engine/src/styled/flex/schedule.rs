//! Feed one item's contents to the shared formatter. The cursor returns
//! to the stack below them and resumes once they have all been laid out.
use super::*;

#[derive(Clone, Copy)]
pub(in crate::styled) struct Context<'a, 'c> {
    pub input: &'a Input<'a>,
    pub parent: &'a Computed,
    pub children: &'c [Entry<'a>],
}

pub(in crate::styled) fn contents<'a>(
    item: &mut ItemBox<'a>,
    context: Context<'a, '_>,
    flow: &mut Flow<'a>,
    lines: &mut Lines<'a>,
    pending: &mut Vec<Visit<'a>>,
    sizes: &mut atomic::Sizes,
    grids: &mut Vec<grid::Rows<'a>>,
) -> &'a Computed {
    let Context {
        input,
        parent,
        children,
    } = context;
    let entry = children[item.range.start];
    let edge = item.edge;
    let heights = item.tall;
    let style = edge.map_or(parent, |e| e.style);
    let image = item.image;
    if let Some(edge) = edge
        && let Some(face) = form::Face::read(input.doc, input.doc.get(entry.id).unwrap())
    {
        // The cursor owns the border box. Fit only the contents here
        // so flex allocation never subtracts the same edges twice.
        let (width, height) = face.intrinsic(style, flow.measure);
        if let Some(probe) = flow.atomic.probe.as_mut() {
            probe.widths = Widths {
                minimum: width,
                preferred: width,
            };
        } else {
            let height = *item.height.get_or_insert(heights.fit(height));
            if item.column {
                // The face is painted here, before heights settle.
                (item.main.grow, item.main.shrink) = (0., 0.);
            }
            flow.block.height = Some(height);
            let bounds = Rect {
                x: flow.block.x,
                y: flow.block.y,
                width: item.width,
                height,
            };
            face.paint(flow, bounds, edge);
            // The face is content, so a column cannot collapse it.
            flow.block.y += height;
        }
        return style;
    }
    if let Some(edge) = edge {
        let node = input.doc.get(entry.id).unwrap();
        let NodeKind::Element { name, attributes } = &node.kind else {
            unreachable!()
        };
        let plan = input.plan.as_ref().unwrap();
        // No marker of an earlier item may wait for this item's lines.
        lines.marker = None;
        if let Some(&n) = plan.numbers.get(&entry.id) {
            if style.list_inside() {
                lines.lead(edge, n, flow);
            } else {
                let left = flow.block.x - edge.inset().left;
                lines.marker = marker::emit(flow, left, style, entry.link, n);
            }
        }
        if picture::replaced(name) {
            if let Some(probe) = flow.atomic.probe.as_mut() {
                // A percentage basis is unresolved in this pass. Keep
                // the intrinsic image floor until placement can cap it.
                let phase = Phase::Intrinsic;
                let width = flow.block.dimensions(style, phase).0;
                if let Some(pic) = image {
                    let natural = pic.natural.size().0;
                    let preferred =
                        if matches!(style.width(), Length::Percent(_) | Length::Calc { .. }) {
                            natural
                        } else {
                            pic.size(style, &flow.block, phase).0
                        };
                    probe.widths = Widths {
                        minimum: natural.min(preferred),
                        preferred,
                    };
                } else if let Some(width) = width {
                    probe.widths = Widths {
                        minimum: width,
                        preferred: width,
                    };
                    return style;
                }
            }
            if image.is_none()
                && let Some(alt) = attributes.get("alt")
            {
                lines.text(
                    alt,
                    Inline::new(style, entry.link),
                    style.white_space(),
                    flow,
                );
            }
        } else if style.display.is_flex() {
            pending.push(row(
                Entry {
                    inherited: style,
                    ..entry
                },
                input,
                flow,
                sizes,
                heights,
            ));
        } else if style.display.is_grid()
            && let nested = (Entry {
                inherited: style,
                ..entry
            })
            && tracks::explicit(nested, input)
        {
            pending.push(tracks::open(nested, input, flow, sizes, heights));
        } else {
            if style.display.is_grid() {
                grid::Rows::begin(grids, (entry.id, style), pending, flow, sizes, heights);
            }
            Visit::children(pending, &node.children, style, entry.link);
            plan.prepend(entry.id, style, pending);
        }
    } else {
        pending.extend(
            children[item.range.clone()]
                .iter()
                .rev()
                .map(|e| Visit::Enter(e.id, e.inherited, e.link, 0)),
        );
    }
    style
}
