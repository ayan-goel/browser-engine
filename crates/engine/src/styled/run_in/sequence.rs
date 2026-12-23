use super::*;

#[derive(Default)]
pub(super) struct Sequence<'a> {
    pub entries: Vec<Entry<'a>>,
    pub destination: Option<NodeId>,
    pub inline_parent: Option<NodeId>,
    pub preserved: bool,
}

impl<'a> Sequence<'a> {
    pub fn finish(&mut self, plan: &mut Plan<'a>) {
        let Some(first) = self.entries.first() else {
            return;
        };
        if let Some(target) = self.destination.take() {
            plan.moved.extend(self.entries.iter().map(|e| e.id));
            plan.prefixes
                .insert(target, std::mem::take(&mut self.entries));
        } else {
            // The normal line builder already groups subsequent inlines.
            // A fresh group must not join preceding text on the same line.
            plan.breaks.insert(first.id);
            // A fallback inside an inline ends with that inline even
            // when its parent has no visible decoration to close.
            if let Some(id) = self.inline_parent {
                plan.ends.insert(id);
            }
            self.entries.clear();
        }
        self.preserved = false;
    }

    pub fn text(&mut self, entry: Entry<'a>, text: &str, plan: &mut Plan<'a>) {
        if self.entries.is_empty() || text.is_empty() {
            return;
        }
        if !text.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\n')) {
            self.finish(plan);
            return;
        }
        // Whitespace between two run-ins travels with the sequence. A
        // preserved gap before a block is visible intervening content.
        let mode = entry
            .text_style
            .expect("text keeps its source style")
            .white_space();
        self.preserved |= !mode.collapses() || mode == WhiteSpace::PreLine && text.contains('\n');
        self.entries.push(entry);
    }
}
