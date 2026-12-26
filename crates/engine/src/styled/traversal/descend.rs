//! Continue below an opened box with the formatter that owns its children.
use super::*;

#[inline(never)]
pub(super) fn descend<'a>(
    contexts: &mut Contexts<'a>,
    parent: visit::Entry<'a>,
    input: &'a Input<'a>,
    pending: &mut Vec<Visit<'a>>,
    lines: &mut Lines<'a>,
    flow: &mut Flow<'a>,
    sizes: &mut atomic::Sizes,
) {
    let visit::Entry {
        id,
        inherited: style,
        link,
    } = parent;
    let probe = contexts.probe;
    let node = input.doc.get(id).expect("an opened box has a node");
    let tracks = style.display.is_grid() && tracks::explicit(parent, input);
    let heights = contexts.heights;
    if style.display.is_grid() && !tracks && probe.is_none() {
        let grids = &mut contexts.grids;
        grid::Rows::begin(grids, (id, style), pending, flow, sizes, heights);
    }
    if let NodeKind::Element { name, .. } = &node.kind {
        if name == "br" {
            lines.finish(flow, Some(style.line_height));
            flow.clear_floats(style.clears(), Default::default());
        } else if name == "wbr" {
            lines.opportunity(flow);
        }
    }
    if style.display.is_flex() || tracks {
        if let Some(probe) = probe {
            // Atomic variants already took the cell-span path above.
            let bounds = sizes.boxes[&id];
            let width = match probe {
                table::Probe::Min => bounds.minimum,
                table::Probe::Max => bounds.preferred,
            };
            lines.widest = lines.widest.max(flow.block.x + width);
        } else if tracks {
            pending.push(tracks::open(parent, input, flow, sizes, heights));
        } else {
            pending.push(flex::row(parent, input, flow, sizes, heights));
        }
        return;
    }
    Visit::children(pending, &node.children, style, link);
    if let Some(plan) = &input.plan {
        plan.prepend(id, style, pending);
    }
}
