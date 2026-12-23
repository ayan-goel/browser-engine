use super::*;

impl<'a> Traversal<'a> {
    pub(super) fn walk(&mut self, mut flow: Flow<'a>) -> Scene {
        let (doc, styles, root) = (self.doc, self.styles, self.root);
        let mut block_style = root;
        let mut lines = Lines::default();
        let mut suspended = Vec::new();
        let mut atoms: Vec<atomic::Suspended<'_>> = Vec::new();
        let sizing = flow.atomic.probe.is_some();
        // Keep formatting contexts off the native call stack even at the
        // parser's maximum nesting depth. Reject foreign style handles by lookup.
        let mut counter = None;
        let mut pending = vec![Visit::Enter(doc.root(), root, None, 0)];
        while let Some(action) = pending.pop() {
            let (id, inherited, mut link, siblings_end) = match action {
                Visit::Enter(id, style, link, end) => {
                    if let Some(plan) = &self.plan
                        && !plan.enter(id, &mut pending, &mut lines, &mut flow)
                    {
                        continue;
                    }
                    (id, style, link, end)
                }
                Visit::Prefix(id, style, link) => (id, style, link, 0),
                Visit::CloseAtomic => {
                    block_style = atoms.pop().expect("paired atomic visits").close(
                        &mut lines,
                        &mut flow,
                        &mut self.sizes,
                    );
                    continue;
                }
                Visit::Boundary(_) | Visit::ResumeSequence => unreachable!("source traversal only"),
                Visit::Finish => {
                    lines.finish(&mut flow, None);
                    continue;
                }
                Visit::RestoreCounter(saved) => {
                    counter = saved;
                    continue;
                }
                Visit::RestoreWrap(before, wraps) => {
                    lines.restore_wrap(before, wraps);
                    continue;
                }
                Visit::End(edge) => {
                    lines.end(edge, &mut flow);
                    continue;
                }
                Visit::Close(start, mut parent, outer, link) => {
                    let resume = suspended.pop().expect("every block suspends its parent");
                    lines.finish_block(&mut flow, resume);
                    if let Some(probe) = flow.atomic.probe.as_mut() {
                        self.sizes.close_block(probe, block_style);
                    } else {
                        start.close(flow.block, &mut parent, block_style, &mut flow.scene, link);
                    }
                    block_style = outer;
                    lines.block_font = outer.font;
                    flow.block = parent;
                    continue;
                }
            };
            let Some(node) = doc.get(id) else { continue };
            let style = match &node.kind {
                NodeKind::Document => inherited,
                NodeKind::Text(text) => {
                    lines.text(
                        self.trimmed.visible(id, text),
                        Inline::new(inherited, link),
                        inherited.white_space(),
                        &mut flow,
                    );
                    continue;
                }
                NodeKind::Element { name, attributes } => {
                    let Some(style) = styles.get(&id) else {
                        continue;
                    };
                    if style.display == Display::None {
                        continue;
                    }
                    let mut id_attr = attributes.get("id");
                    let ordinal = if let Some(plan) = &self.plan {
                        link = plan.links.get(&id).copied().or(link);
                        id_attr = id_attr.filter(|key| plan.anchors.get(key.as_str()) == Some(&id));
                        plan.numbers.get(&id).copied()
                    } else {
                        link = links::register(name, attributes, &mut flow.scene).or(link);
                        marker::number(
                            style.display,
                            name,
                            attributes,
                            &mut counter,
                            &mut pending,
                            siblings_end,
                        )
                    };
                    let block = style.display.is_block();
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
                        .then(|| self.sizes.picture(id, self.picture, sizing))
                        .flatten()
                        .filter(|p| p.width > 0 && p.height > 0);
                    if block {
                        if name == "img" {
                            lines.finish(&mut flow, None);
                            lines.marker = None;
                            if let Some(probe) = flow.atomic.probe.as_mut() {
                                probe.image(style, attributes, image, flow.measure);
                            } else {
                                picture::block(
                                    &mut flow, style, attributes, image, link, ordinal, id_attr,
                                );
                            }
                            continue;
                        }
                        suspended.push(lines.finish_block(&mut flow, Default::default()));
                        if let Some(probe) = flow.atomic.probe.as_mut() {
                            self.sizes.blocks.push(std::mem::take(probe));
                        }
                        let dimensions = flow.block.dimensions(style);
                        let (start, child) = BoxStart::open(
                            &mut flow.block,
                            style,
                            &flow.scene,
                            dimensions,
                            node.parent == Some(doc.root()) || style.display.is_flow_root(),
                        );
                        let parent = std::mem::replace(&mut flow.block, child);
                        if let Some(number) = ordinal {
                            lines.marker = marker::emit(&mut flow, start.left, style, link, number);
                        }
                        // Tab stops use the enclosing block's font even inside styled spans.
                        pending.push(Visit::Close(start, parent, block_style, link));
                        block_style = style;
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
                        if style.display.is_atomic() {
                            atoms.push(atomic::Suspended::open(
                                id,
                                edge,
                                block_style,
                                inherited.white_space().wraps(),
                                &mut lines,
                                &mut flow,
                                &self.sizes,
                            ));
                            pending.push(Visit::CloseAtomic);
                            block_style = style;
                        } else if edge.needed() {
                            lines.start(edge);
                            pending.push(Visit::End(edge));
                        }
                        if let Some(span) = marker {
                            lines.marker(span, style.white_space().wraps(), &mut flow);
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
                    if name == "br" {
                        lines.finish(&mut flow, Some(style.line_height));
                    }
                    style
                }
                _ => continue,
            };
            Visit::children(&mut pending, &node.children, style, link);
            if let Some(plan) = &self.plan {
                plan.prepend(id, style, &mut pending);
            }
        }
        lines.finish(&mut flow, None);
        flow.block.gap();
        flow.scene.height = flow.scene.height.max(flow.block.y);
        flow.scene
    }
}
