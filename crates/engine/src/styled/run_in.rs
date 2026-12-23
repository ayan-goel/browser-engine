//! CSS Display 3 §5 changes box parents only. Bind source-ordered state
//! before moving prefixes so a later block cannot claim an earlier ID,
//! counter value or keyboard link index.
use super::*;
use std::collections::HashSet;

#[derive(Clone, Copy)]
struct Entry<'a> {
    id: NodeId,
    text_style: Option<&'a Computed>,
    link: Option<usize>,
}

#[derive(Default)]
pub(super) struct Plan<'a> {
    prefixes: HashMap<NodeId, Vec<Entry<'a>>>,
    moved: HashSet<NodeId>,
    breaks: HashSet<NodeId>,
    ends: HashSet<NodeId>,
    pub blocks: HashSet<NodeId>,
    pub anchors: HashMap<&'a str, NodeId>,
    pub links: HashMap<NodeId, usize>,
    pub numbers: HashMap<NodeId, i64>,
}

mod sequence;
use sequence::Sequence;

impl<'a> Plan<'a> {
    pub fn collect(
        doc: &'a Document,
        styles: &'a HashMap<NodeId, Computed>,
        root: &'a Computed,
        trimmed: &trim::TextRanges,
        scene: &mut Scene,
    ) -> Option<Self> {
        // No additional traversal storage for pages using ordinary flow.
        if !styles.values().any(|s| s.display.is_run_in()) {
            return None;
        }
        let mut plan = Self::default();
        let mut sequence = Sequence::default();
        let mut counter = None;
        let mut stack = vec![Visit::Enter(doc.root(), root, None, 0)];
        let mut heading: Option<Entry<'a>> = None;
        while let Some(action) = stack.pop() {
            let (id, inherited, mut link, end) = match action {
                Visit::Enter(id, style, link, end) => (id, style, link, end),
                Visit::RestoreCounter(saved) => {
                    counter = saved;
                    continue;
                }
                Visit::Boundary(parent) => {
                    if let Some(entry) = heading.take() {
                        if plan.blocks.contains(&entry.id) {
                            sequence.finish(&mut plan);
                        } else {
                            sequence.entries.push(entry);
                            sequence.preserved = false;
                        }
                    } else {
                        sequence.finish(&mut plan);
                    }
                    sequence.inline_parent = parent;
                    continue;
                }
                _ => unreachable!("only source traversal events"),
            };
            let Some(node) = doc.get(id) else { continue };
            let style = match &node.kind {
                NodeKind::Document => inherited,
                NodeKind::Text(text) if heading.is_none() => {
                    sequence.text(
                        Entry {
                            id,
                            text_style: Some(inherited),
                            link,
                        },
                        trimmed.visible(id, text),
                        &mut plan,
                    );
                    continue;
                }
                NodeKind::Element { name, attributes } => {
                    let Some(style) = styles.get(&id) else {
                        continue;
                    };
                    let display = style.display;
                    if display == Display::None {
                        continue;
                    }
                    let entry = Entry {
                        id,
                        text_style: None,
                        link,
                    };
                    if let Some(index) = links::register(name, attributes, scene) {
                        plan.links.insert(id, index);
                        link = Some(index);
                    }
                    if display != Display::Contents {
                        if let Some(anchor) = attributes.get("id") {
                            plan.anchors.entry(anchor).or_insert(id);
                        }
                        if let Some(value) =
                            marker::number(display, name, attributes, &mut counter, &mut stack, end)
                        {
                            plan.numbers.insert(id, value);
                        }
                        if let Some(parent) = heading {
                            // A block child would require an atomic inline flow
                            // root. Keep the entire heading separate instead.
                            if display.is_block() {
                                plan.blocks.insert(parent.id);
                            }
                        } else {
                            stack.push(Visit::Boundary(sequence.inline_parent));
                            if display.is_run_in() {
                                heading = Some(entry);
                            } else if !sequence.entries.is_empty()
                                && !sequence.preserved
                                && matches!(display, Display::Block | Display::ListItem)
                                && !matches!(name.as_str(), "img" | "br")
                            {
                                // Descend without copying a prefix at each
                                // level. Only its final destination consumes it.
                                sequence.destination = Some(id);
                            } else {
                                sequence.finish(&mut plan);
                            }
                            if heading.is_none() {
                                sequence.inline_parent = (!display.is_block()).then_some(id);
                            }
                        }
                    }
                    style
                }
                _ => continue,
            };
            let end = stack.len();
            stack.extend(
                node.children
                    .iter()
                    .rev()
                    .map(|&id| Visit::Enter(id, style, link, end)),
            );
        }
        sequence.finish(&mut plan);
        Some(plan)
    }

    pub fn enter(
        &self,
        id: NodeId,
        stack: &mut Vec<Visit<'a>>,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'_>,
    ) -> bool {
        if self.moved.contains(&id) {
            return false;
        }
        if self.breaks.contains(&id) {
            lines.finish(flow, None);
        }
        if self.ends.contains(&id) {
            stack.push(Visit::Finish);
        }
        true
    }

    pub fn prepend(&mut self, id: NodeId, block: &'a Computed, stack: &mut Vec<Visit<'a>>) {
        // Whitespace text keeps its source style. A box has its own
        // computed style, but the new parent governs image boundaries.
        if let Some(entries) = self.prefixes.remove(&id) {
            stack.extend(
                entries
                    .into_iter()
                    .rev()
                    .map(|e| Visit::Prefix(e.id, e.text_style.unwrap_or(block), e.link)),
            );
        }
    }
}
