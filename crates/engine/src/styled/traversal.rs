use super::*;

mod contexts;
use contexts::Contexts;

pub(super) fn walk<'a>(
    input: &'a Input<'a>,
    mut flow: Flow<'a>,
    tables: &'a table::Tables<'a>,
    sizes: &mut atomic::Sizes,
    block_style: &'a Computed,
    mut pending: Vec<Visit<'a>>,
    probe: Option<table::Probe>,
) -> (Flow<'a>, f64) {
    let mut contexts = Contexts::new(block_style, probe);
    let mut lines = Lines::for_font(block_style.font);
    lines.max_content = matches!(probe, Some(table::Probe::Max));
    let plan = &input.plan;
    let ruby = ruby::Context::new(input.doc, input.styles, &input.trimmed, plan.as_ref());
    // Keep formatting contexts off the native call stack even at the
    // parser's maximum nesting depth. Reject foreign style handles by lookup.

    while let Some(action) = pending.pop() {
        let (id, inherited, mut link, siblings_end) = match action {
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
                let block = style.display.is_block();
                if block {
                    contexts.begin_item(&mut pending, &mut lines, &mut flow);
                }
                if style.display.is_table()
                    && let Some(grid) = tables.get(id)
                {
                    contexts.table(
                        grid,
                        inherited.white_space().wraps(),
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
                if block {
                    if name == "img" {
                        lines.finish(&mut flow, None);
                        if probe.is_some() {
                            lines.widest = lines
                                .widest
                                .max(table::image_width(&flow, style, attributes, image));
                        }
                        lines.marker = None;
                        if let Some(intrinsic) = flow.atomic.probe.as_mut() {
                            intrinsic.image(style, attributes, image, flow.measure);
                        } else {
                            picture::block(
                                &mut flow, style, attributes, image, link, ordinal, id_attr,
                            );
                        }
                        continue;
                    }
                    contexts
                        .suspended
                        .push(lines.finish_block(&mut flow, Default::default()));
                    if probe.is_some() {
                        contexts.widths.open(&flow, style, &mut lines);
                    }
                    if let Some(intrinsic) = flow.atomic.probe.as_mut() {
                        sizes.blocks.push(std::mem::take(intrinsic));
                    }
                    let item = contexts.block_style.display.is_grid();
                    let fit = item && grid::fits_content(style);
                    let mut dimensions = flow.block.dimensions(style);
                    if fit && flow.atomic.probe.is_none() && probe.is_none() {
                        dimensions.0 = Some(grid::fit(id, style, &flow.block, sizes));
                    }
                    let (start, child) = BoxStart::open(
                        &mut flow.block,
                        style,
                        &flow.scene,
                        dimensions,
                        node.parent == Some(input.doc.root())
                            || style.display.is_flow_root()
                            || style.display.is_grid()
                            || item,
                    );
                    let parent = std::mem::replace(&mut flow.block, child);
                    if let Some(number) = ordinal {
                        lines.marker = marker::emit(&mut flow, start.left, style, link, number);
                    }
                    // Tab stops use the enclosing block's font even inside styled spans.
                    pending.push(Visit::Close(start, parent, contexts.block_style, link));
                    if flow.atomic.probe.is_some() && (style.display.is_grid() || fit) {
                        pending.push(Visit::MeasureBox(id));
                    }
                    contexts.block_style = style;
                    lines.block_font = style.font;
                    if let Some(anchor) = id_attr {
                        flow.scene
                            .anchors
                            .entry(anchor.clone())
                            .or_insert(flow.block.y);
                    }
                } else if style.display.is_inline() {
                    let edge = InlineBox::new(&mut flow, style, link, id_attr);
                    let marker = ordinal.and_then(|n| marker::inside(edge, n));
                    if name == "img"
                        && let Some(replacement) =
                            Replacement::resolve(edge, attributes, image, &flow)
                    {
                        lines.image(
                            replacement,
                            marker,
                            inherited.white_space().wraps(),
                            &mut flow,
                        );
                        continue;
                    }
                    if style.display.is_atomic_flow() {
                        let wraps = inherited.white_space().wraps();
                        if let Some(probe) = probe {
                            sizes.cell_span(id, edge, probe, wraps, &mut lines, &mut flow);
                            continue;
                        }
                        contexts.atoms.push(atomic::Suspended::open(
                            id,
                            edge,
                            contexts.block_style,
                            wraps,
                            &mut lines,
                            &mut flow,
                            sizes,
                        ));
                        pending.push(Visit::CloseAtomic);
                        contexts.block_style = style;
                    } else if edge.needed() {
                        lines.start(edge);
                        pending.push(Visit::End(edge));
                    }
                    if let Some(span) = marker {
                        lines.word_part(span, style.white_space().wraps(), &mut flow);
                    }
                    if name == "img" {
                        if let Some(alt) = attributes.get("alt") {
                            lines.text(
                                alt,
                                Inline::new(style, link),
                                style.white_space(),
                                &mut flow,
                            );
                        }
                        continue;
                    }
                }
                if style.display.is_grid() {
                    contexts.begin_grid(id, &mut pending, &mut flow, sizes);
                }
                if name == "br" {
                    lines.finish(&mut flow, Some(style.line_height));
                }
                style
            }
            _ => continue,
        };
        Visit::children(&mut pending, &node.children, style, link);
        if let Some(plan) = plan {
            plan.prepend(id, style, &mut pending);
        }
    }
    lines.finish(&mut flow, None);
    (flow, lines.widest)
}
