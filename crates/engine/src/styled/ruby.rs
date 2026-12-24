//! A text column stays in its surrounding word until the final line fits.
//! Anonymous wrappers have no DOM identity, style entry or independent link.
use super::*;
use inline::{Part, Span};

mod source;
use source::Source;

pub(super) struct Context<'a, 'b> {
    doc: &'a Overlay<'a>,
    styles: &'a HashMap<NodeId, Computed>,
    trimmed: &'b trim::TextRanges,
    plan: Option<&'b run_in::Plan<'a>>,
}

impl<'a, 'b> Context<'a, 'b> {
    pub fn new(
        doc: &'a Overlay<'a>,
        styles: &'a HashMap<NodeId, Computed>,
        trimmed: &'b trim::TextRanges,
        plan: Option<&'b run_in::Plan<'a>>,
    ) -> Self {
        Self {
            doc,
            styles,
            trimmed,
            plan,
        }
    }

    pub fn pair(
        &self,
        id: NodeId,
        parent: &'a Computed,
        link: Option<usize>,
        pending: &mut Vec<Visit<'a>>,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'_>,
    ) -> bool {
        let node = self.doc.get(id).unwrap();
        if let NodeKind::Text(text) = &node.kind {
            if parent.white_space().preserves_breaks() {
                return false;
            }
            if self.trimmed.visible(id, text).trim_ascii().is_empty() {
                // Only edge whitespace disappears. Inter-segment separators
                // retain their usual advance and wrap opportunity.
                let siblings = &self.doc.get(node.parent.unwrap()).unwrap().children;
                return siblings.len() > 1
                    && (siblings.first() == Some(&id) || siblings.last() == Some(&id));
            }
        }
        let Some((count, annotation)) = self.following(id, pending) else {
            return false;
        };
        // Validate both subtrees before taking any visits or reserving IDs.
        // Unsupported structures must remain intact for ordinary traversal.
        let Some(base) = Source::read(self, id, parent) else {
            return false;
        };
        let Some(note) = Source::read(self, annotation, parent) else {
            return false;
        };
        pending.truncate(pending.len() - count);
        let hidden = base.text().eq(note.text());
        let base = base.measure(self, link, flow);
        let note = (!hidden).then(|| note.measure(self, link, flow));
        let width = note
            .as_ref()
            .map_or(base.width, |n| base.width.max(n.width));
        let height = parent.line_height.max(base.strut).max(base.height);
        let column = Column { base, note, height };
        // Like an inside marker, a column keeps adjacent Latin letters in
        // its word. Only ordinary separators can break between columns.
        lines.word_part(
            Span {
                part: Part::Ruby(Box::new(column)),
                width,
            },
            parent.white_space().wraps(),
            flow,
        );
        true
    }

    fn following(&self, base: NodeId, pending: &[Visit<'_>]) -> Option<(usize, NodeId)> {
        let parent = self.doc.get(base)?.parent;
        for (i, visit) in pending.iter().rev().enumerate() {
            let Visit::Enter(id, ..) = *visit else {
                return None;
            };
            let node = self.doc.get(id)?;
            if node.parent != parent {
                return None;
            }
            match &node.kind {
                NodeKind::Comment(_) => continue,
                NodeKind::Text(text) if self.trimmed.visible(id, text).trim_ascii().is_empty() => {
                    continue;
                }
                NodeKind::Element { .. } => match self.styles.get(&id)?.display {
                    Display::None => continue,
                    Display::RubyText => return Some((i + 1, id)),
                    _ => return None,
                },
                _ => return None,
            }
        }
        None
    }
}

#[derive(Clone)]
pub(super) struct Column<'a> {
    base: Row<'a>,
    note: Option<Row<'a>>,
    pub height: f64,
}

impl Column<'_> {
    pub fn extra(&self, line: f64) -> f64 {
        // Spend the upper half-leading first. Sibling columns share the
        // maximum shortfall, leaving ordinary text aligned with the bases.
        let room = (line - self.base.height) / 2.;
        self.note
            .as_ref()
            .map_or(0., |note| (note.height - room).max(0.))
    }

    pub fn place(self, flow: &mut Flow<'_>, x: f64, width: f64, height: f64) {
        let y = flow.block.y;
        let top = y + (height - self.base.height) / 2.;
        let middle = x + width / 2.;
        self.base.place(flow, middle, top);
        if let Some(note) = self.note {
            let row_y = top - note.height;
            note.place(flow, middle, row_y);
        }
        flow.block.y = y;
    }
}

#[derive(Clone)]
struct Row<'a> {
    spans: Vec<Span<'a>>,
    width: f64,
    height: f64,
    strut: f64,
}

impl Row<'_> {
    fn place(mut self, flow: &mut Flow<'_>, middle: f64, top: f64) {
        flow.block.y = top;
        // Source accepts only inline edges and text, so this cannot recurse
        // into a second column or suspend the surrounding block.
        fragments::paint(
            flow,
            &mut self.spans,
            &mut Vec::new(),
            middle - self.width / 2.,
            self.height,
            None,
        );
    }
}
