//! Where new nodes go, and the limits that every element passes.
use super::{super::MAX_DEPTH, *};

/// A parent, the child to stay in front of, and the depth of a new element.
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub parent: NodeId,
    pub before: Option<NodeId>,
    pub depth: usize,
}

impl Builder {
    /// The place for a child of the open element at `target`. Content that
    /// a table cannot hold goes in front of the innermost table instead.
    pub(super) fn place(&mut self, target: usize) -> Place {
        let Some(&entry) = self.open.get(target) else {
            return Place {
                parent: self.document.root(),
                before: None,
                depth: 1,
            };
        };
        let inside = |entry: Open| Place {
            parent: entry.id,
            before: None,
            depth: entry.depth + 1,
        };
        if !self.foster || !entry.tag.table_part() {
            return inside(entry);
        }
        let outer = self
            .open
            .iter()
            .rposition(|entry| matches!(entry.tag, Tag::Table | Tag::Template))
            .unwrap_or(0);
        self.steps += self.open.len() - outer;
        let table = self.open[outer];
        if table.tag != Tag::Table {
            return inside(table);
        }
        let parent = self.document.get(table.id).and_then(|node| node.parent);
        Place {
            parent: parent.unwrap_or(table.id),
            before: Some(table.id),
            depth: table.depth,
        }
    }

    pub(super) fn here(&mut self) -> Place {
        self.place(self.open.len().wrapping_sub(1))
    }

    /// Insert without opening, for elements that never have content.
    pub(super) fn insert_void(&mut self, token: &mut Start) -> Result<Open, ParseError> {
        let kind = NodeKind::Element {
            name: std::mem::take(&mut token.name),
            attributes: std::mem::take(&mut token.attributes),
        };
        self.insert_kind(kind, token.tag)
    }

    pub(super) fn insert_kind(&mut self, kind: NodeKind, tag: Tag) -> Result<Open, ParseError> {
        let place = self.here();
        // INVARIANT: depth counts tree ancestors, not open elements. Style
        // and layout recurse over the finished tree.
        if place.depth > MAX_DEPTH {
            return Err(ParseError::Limit("nesting"));
        }
        let (id, visited) = self.document.insert_new(place.parent, place.before, kind)?;
        self.steps += visited;
        Ok(Open {
            id,
            tag,
            depth: place.depth,
        })
    }

    pub(super) fn insert(&mut self, token: &mut Start) -> Result<Open, ParseError> {
        // The stack itself must also stay short, since each check walks it.
        if self.open.len() >= MAX_DEPTH {
            return Err(ParseError::Limit("nesting"));
        }
        let entry = self.insert_void(token)?;
        self.open.push(entry);
        Ok(entry)
    }

    pub(super) fn insert_implied(&mut self, tag: Tag) -> Result<Open, ParseError> {
        self.insert(&mut Start::implied(tag))
    }

    pub(super) fn insert_text(&mut self, text: String) -> Step {
        let place = self.here();
        self.steps += self
            .document
            .insert_text(place.parent, place.before, text)?;
        Ok(Done)
    }

    /// Run body rules for content that is misplaced inside a table.
    pub(super) fn fostered(&mut self, run: impl FnOnce(&mut Self) -> Step) -> Step {
        self.foster = true;
        let flow = run(self);
        self.foster = false;
        flow
    }
}
