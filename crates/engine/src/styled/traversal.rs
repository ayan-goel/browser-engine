use super::*;

mod block;
mod contexts;
mod inline_box;
mod overflow;
use contexts::Contexts;

pub(super) fn walk<'a>(
    input: &'a Input<'a>,
    mut flow: Flow<'a>,
    tables: &'a table::Tables<'a>,
    sizes: &mut atomic::Sizes,
    block_style: &'a Computed,
    mut pending: Vec<Visit<'a>>,
    probe: Option<table::Probe>,
) -> (Flow<'a>, f64, Vec<sticky::Layer>) {
    let mut contexts = Contexts::new(block_style, probe, input.offsets);
    let mut lines = Lines::container(block_style);
    lines.table_probe = probe;
    let plan = &input.plan;
    let ruby = ruby::Context::new(input.doc, input.styles, &input.trimmed, plan.as_ref());
    // Keep formatting contexts off the native call stack even at the
    // parser's maximum nesting depth. Reject foreign style handles by lookup.

    while let Some(action) = pending.pop() {
        let mut layer = false;
        let mut used_width = None;
        let (id, inherited, mut link, siblings_end) = match action {
            Visit::Positioned(id, link, width) => {
                layer = true;
                used_width = width;
                (id, input.root, link, 0)
            }
            Visit::Enter(id, style, link, end) => {
                if tables.skips(id) {
                    continue;
                }
                if let Some(plan) = plan
                    && !plan.enter(id, &mut pending, &mut lines, &mut flow)
                {
                    continue;
                }
                (id, style, link, end)
            }
            Visit::Prefix(id, style, link) => (id, style, link, 0),
            action => {
                contexts.resume(action, &mut pending, &mut lines, &mut flow, sizes);
                continue;
            }
        };
        let Some(node) = input.doc.get(id) else {
            continue;
        };
        let style = match &node.kind {
            NodeKind::Document => inherited,
            NodeKind::Text(text) => {
                if inherited.display.is_ruby()
                    && ruby.pair(id, inherited, link, &mut pending, &mut lines, &mut flow)
                {
                    continue;
                }
                lines.text(
                    input.trimmed.visible(id, text),
                    Inline::new(inherited, link),
                    inherited.white_space(),
                    &mut flow,
                );
                continue;
            }
            NodeKind::Element { name, attributes } => {
                let Some(style) = input.styles.get(&id) else {
                    continue;
                };
                if style.display == Display::None {
                    continue;
                }
                if !layer && style.positioned() {
                    if probe.is_none() && flow.atomic.probe.is_none() {
                        if contexts.block_style.display.is_grid() {
                            contexts
                                .grids
                                .last_mut()
                                .expect("open grid")
                                .position(id, link);
                        } else {
                            lines.position(id, link, style.position.inline_origin(), &mut flow);
                        }
                    }
                    continue;
                }
                let block = style.display.is_block();
                let root = node.parent == Some(input.doc.root());
                // Direct flex items are laid out by the row cursor. Grid
                // items and the document root keep their normal box roles.
                let side = if block && !root && !contexts.block_style.display.is_grid() {
                    style.float()
                } else {
                    Float::None
                };
                if side != Float::None {
                    lines.finish(&mut flow, None);
                }
                if block {
                    contexts.begin_item(&mut pending, &mut lines, &mut flow);
                }
                if style.display.is_table()
                    && let Some(grid) = tables.get(id)
                {
                    contexts.table(
                        grid,
                        (inherited.white_space().wraps(), side),
                        &mut pending,
                        &mut lines,
                        &mut flow,
                        probe,
                    );
                    continue;
                }
                if style.display == Display::RubyBase
                    && ruby.pair(id, inherited, link, &mut pending, &mut lines, &mut flow)
                {
                    continue;
                }
                let (owner, id_attr) =
                    links::bind(id, name, attributes, plan.as_ref(), &mut flow.scene);
                link = owner.or(link);
                let ordinal = if let Some(plan) = plan {
                    plan.numbers.get(&id).copied()
                } else {
                    marker::number(
                        style.display,
                        name,
                        attributes,
                        &mut contexts.counter,
                        &mut pending,
                        siblings_end,
                    )
                };
                // Contents passes style and link ownership to children without
                // opening a box or reserving an anchor. Restore image wrapping
                // on exit even when there was no inline fragment to close.
                if !block && style.white_space().wraps() != inherited.white_space().wraps() {
                    pending.push(Visit::RestoreWrap(
                        lines.content_count(),
                        inherited.white_space().wraps(),
                    ));
                }
                let image = (name == "img")
                    .then(|| {
                        sizes.picture(
                            id,
                            input.picture,
                            probe.is_some() || flow.atomic.probe.is_some(),
                        )
                    })
                    .flatten()
                    .filter(|p| p.width > 0 && p.height > 0);
                let entry = block::Entry {
                    id,
                    style,
                    link,
                    ordinal,
                    id_attr,
                    used_width,
                    root,
                };
                let control = form::Face::read(input.doc, node);
                if block && side == Float::None {
                    if let Some(face) = control {
                        entry.control(&mut lines, &mut flow, face, probe);
                        continue;
                    }
                    if name == "img" {
                        entry.image(&mut lines, &mut flow, attributes, image, probe);
                        continue;
                    }
                    if style.sticky() && probe.is_none() && flow.atomic.probe.is_none() {
                        contexts
                            .sticky
                            .begin(input, id, contexts.suspended.len(), style);
                    }
                    entry.open(
                        &mut contexts,
                        &mut pending,
                        &mut lines,
                        &mut flow,
                        sizes,
                        probe,
                    );
                } else if style.display.is_inline() || side != Float::None {
                    let item = inline_box::Item {
                        entry,
                        side,
                        control,
                        wraps: inherited.white_space().wraps(),
                        image: (name == "img").then_some((attributes, image)),
                    };
                    if item.open(
                        &mut contexts,
                        &mut pending,
                        &mut lines,
                        &mut flow,
                        sizes,
                        probe,
                    ) {
                        continue;
                    }
                }
                if style.display.is_grid() && probe.is_none() {
                    let heights = contexts.heights;
                    grid::Rows::begin(
                        &mut contexts.grids,
                        (id, style),
                        &mut pending,
                        &mut flow,
                        sizes,
                        heights,
                    );
                }
                if name == "br" {
                    lines.finish(&mut flow, Some(style.line_height));
                }
                style
            }
            _ => continue,
        };
        if style.display.is_flex() {
            if let Some(probe) = probe {
                // Atomic variants already took the cell-span path above.
                let bounds = sizes.boxes[&id];
                let width = match probe {
                    table::Probe::Min => bounds.minimum,
                    table::Probe::Max => bounds.preferred,
                };
                lines.widest = lines.widest.max(flow.block.x + width);
            } else {
                let parent = visit::Entry {
                    id,
                    inherited: style,
                    link,
                };
                pending.push(flex::row(parent, input, &mut flow, sizes, contexts.heights));
            }
            continue;
        }
        Visit::children(&mut pending, &node.children, style, link);
        if let Some(plan) = plan {
            plan.prepend(id, style, &mut pending);
        }
    }
    lines.finish(&mut flow, None);
    flow.contain_floats();
    (flow, lines.widest, contexts.sticky.ready)
}
