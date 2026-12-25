//! The stack of open elements and the searches that end tags need.
use super::{Builder, NodeId, NodeKind, Scope, Tag};

#[derive(Clone, Copy, Debug)]
pub(super) struct Open {
    pub id: NodeId,
    pub tag: Tag,
    /// Elements from `html` to this one in the tree, both included. Later
    /// layout recurses that far, which the stack length alone cannot tell
    /// once an outer element was removed from the middle.
    pub depth: usize,
}

impl Builder {
    pub(super) fn current(&self) -> Option<Tag> {
        self.open.last().map(|entry| entry.tag)
    }

    pub(super) fn pop(&mut self) {
        // INVARIANT: `html` stays open, so content always has a parent.
        if self.open.len() > 1 {
            self.open.pop();
        }
    }

    pub(super) fn pop_until(&mut self, hit: impl Fn(Tag) -> bool) {
        while self.open.len() > 1 {
            self.steps += 1;
            if self.open.pop().is_some_and(|entry| hit(entry.tag)) {
                break;
            }
        }
    }

    /// Drop open elements down to a table, group or row that takes a child.
    pub(super) fn pop_to(&mut self, keep: impl Fn(Tag) -> bool) {
        while self.open.len() > 1
            && self
                .current()
                .is_some_and(|tag| tag != Tag::Template && !keep(tag))
        {
            self.steps += 1;
            self.open.pop();
        }
    }

    pub(super) fn position(&mut self, id: NodeId) -> Option<usize> {
        let at = self.open.iter().rposition(|entry| entry.id == id);
        self.steps += self.open.len() - at.unwrap_or(0);
        at
    }

    pub(super) fn has(&mut self, scope: Scope, hit: impl Fn(Tag) -> bool) -> bool {
        for entry in self.open.iter().rev() {
            self.steps += 1;
            if hit(entry.tag) {
                return true;
            }
            if scope.stops(entry.tag) {
                break;
            }
        }
        false
    }

    /// Whether the element at `at` is in the default scope.
    pub(super) fn reaches(&mut self, at: usize) -> bool {
        self.steps += self.open.len() - at;
        !self.open[at + 1..]
            .iter()
            .any(|entry| Scope::Default.stops(entry.tag))
    }

    pub(super) fn imply_ends(&mut self, except: Option<Tag>) {
        while self
            .current()
            .is_some_and(|tag| tag.implied_end() && Some(tag) != except)
        {
            self.steps += 1;
            self.pop();
        }
    }

    pub(super) fn close_p(&mut self) {
        if self.has(Scope::Button, |tag| tag == Tag::P) {
            self.pop_until(|tag| tag == Tag::P);
        }
    }

    /// Close the nearest open element of this name unless a special element
    /// is nearer.
    pub(super) fn close_other(&mut self, tag: Tag, name: &str) {
        for at in (1..self.open.len()).rev() {
            self.steps += 1;
            let entry = self.open[at];
            let same = entry.tag == tag
                && (tag != Tag::Other
                    || matches!(self.document.get(entry.id).map(|node| &node.kind),
                        Some(NodeKind::Element { name: known, .. }) if known == name));
            if same {
                self.open.truncate(at);
                return;
            }
            if entry.tag.special() {
                return;
            }
        }
    }
}
