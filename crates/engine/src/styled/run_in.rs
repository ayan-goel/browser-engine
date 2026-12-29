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
    pub anchors: HashMap<&'a str, NodeId>,
    pub links: HashMap<NodeId, usize>,
    pub numbers: HashMap<NodeId, i64>,
    pub positioned: HashMap<NodeId, usize>,
}

mod sequence;
use sequence::Sequence;

impl<'a> Plan<'a> {
    pub fn collect(
        doc: &'a Overlay<'a>,
        styles: &'a HashMap<NodeId, Computed>,
        root: &'a Computed,
        trimmed: &trim::TextRanges,
        scene: &mut Scene,
    ) -> Self {
        let mut plan = Self::default();
        let mut sequence = Sequence::default();
        let mut contexts = Vec::new();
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
                Visit::ResumeSequence => {
                    sequence.finish(&mut plan);
                    (sequence, heading) = contexts.pop().expect("paired atomic context");
                    continue;
                }
                Visit::Boundary(parent) => {
                    if let Some(entry) = heading.take() {
                        sequence.entries.push(entry);
                        sequence.preserved = false;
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
                    // Column boxes cannot contain ordinary descendants.
                    // Ignore them before they can claim IDs or list numbers.
                    let columns = inherited.display == Display::TableColumnGroup;
                    if display == Display::None
                        || columns && !matches!(display, Display::TableColumn | Display::Contents)
                    {
                        continue;
                    }
                    let entry = Entry {
                        id,
                        text_style: None,
                        link,
                    };
                    if let Some(index) = links::register(doc, id, name, attributes, scene) {
                        plan.links.insert(id, index);
                        link = Some(index);
                    }
                    if display != Display::Contents {
                        if let Some(anchor) = attributes.get("id") {
                            plan.anchors.entry(anchor).or_insert(id);
                        }
                        if let Some(value) = marker::number(
                            display,
                            (name, attributes),
                            &mut counter,
                            &mut stack,
                            end,
                            || marker::owned(doc, styles, id),
                        ) {
                            plan.numbers.insert(id, value);
                        }
                        if style.positioned() || style.sticky() || style.relative() {
                            plan.positioned.insert(id, plan.positioned.len());
                        }
                        // Only out-of-flow siblings leave the sequence intact.
                        if !style.positioned() && heading.is_none() {
                            stack.push(Visit::Boundary(sequence.inline_parent));
                            if display.is_run_in() {
                                heading = Some(entry);
                            } else if !sequence.entries.is_empty()
                                && !sequence.preserved
                                && matches!(display, Display::Block | Display::ListItem)
                                && !picture::replaced(name)
                                && !matches!(name.as_str(), "br" | "input" | "button")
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
                        if display.is_atomic() || style.positioned() {
                            // Only the principal box travels with an outer
                            // sequence. Its children can form their own.
                            contexts.push((std::mem::take(&mut sequence), heading.take()));
                            stack.push(Visit::ResumeSequence);
                        }
                    }
                    if display == Display::TableColumn {
                        continue;
                    }
                    // A boxless wrapper still leaves the group as the parent.
                    if columns { inherited } else { style }
                }
                _ => continue,
            };
            Visit::children(&mut stack, &node.children, style, link);
        }
        sequence.finish(&mut plan);
        plan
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

    pub fn prepend(&self, id: NodeId, block: &'a Computed, stack: &mut Vec<Visit<'a>>) {
        // Intrinsic probes need the same prefix as the final walk.
        // Whitespace text keeps its source style. A box has its own
        // computed style, but the new parent governs image boundaries.
        if let Some(entries) = self.prefixes.get(&id) {
            stack.extend(
                entries
                    .iter()
                    .rev()
                    .map(|e| Visit::Prefix(e.id, e.text_style.unwrap_or(block), e.link)),
            );
        }
    }
}
