//! Tree changes that only the parser makes. They return the number of
//! siblings visited, so that misplaced content is charged for its search.
use super::{BTreeMap, Document, NodeId, NodeKind, ParseError};
use crate::html::{MAX_ATTRIBUTES, MAX_TOKEN};

impl Document {
    pub(in crate::html) fn set_quirks(&mut self, quirks: crate::html::Quirks) {
        self.quirks = quirks;
    }

    /// Position of `before` among the children, searching from the end.
    /// The parser moves recent nodes, so the distance is nearly always short.
    fn slot(&self, parent: NodeId, before: Option<NodeId>) -> (usize, usize) {
        let children = &self.nodes[parent.index].children;
        let at = before
            .and_then(|id| children.iter().rposition(|&child| child == id))
            .unwrap_or(children.len());
        (at, children.len() - at)
    }

    pub(in crate::html) fn insert_new(
        &mut self,
        parent: NodeId,
        before: Option<NodeId>,
        kind: NodeKind,
    ) -> Result<(NodeId, usize), ParseError> {
        let id = self.allocate(kind).ok_or(ParseError::Limit("nodes"))?;
        Ok((id, self.insert_node(parent, before, id)))
    }

    pub(in crate::html) fn insert_node(
        &mut self,
        parent: NodeId,
        before: Option<NodeId>,
        child: NodeId,
    ) -> usize {
        if before.is_none() {
            self.attach(parent, child);
            return 0;
        }
        let (at, distance) = self.slot(parent, before);
        self.nodes[child.index].parent = Some(parent);
        self.nodes[parent.index].children.insert(at, child);
        distance
    }

    pub(in crate::html) fn detach(&mut self, child: NodeId) -> usize {
        let Some(parent) = self.nodes[child.index].parent.take() else {
            return 0;
        };
        let (at, distance) = self.slot(parent, Some(child));
        self.nodes[parent.index].children.remove(at);
        distance
    }

    /// Give every child of `from` to `to`, which must have none of its own.
    pub(in crate::html) fn move_children(&mut self, from: NodeId, to: NodeId) -> usize {
        debug_assert!(self.nodes[to.index].children.is_empty());
        let children = std::mem::take(&mut self.nodes[from.index].children);
        for child in &children {
            self.nodes[child.index].parent = Some(to);
        }
        let count = children.len();
        self.nodes[to.index].children = children;
        count
    }

    /// Insert text, joining it to text that already ends at that place.
    pub(in crate::html) fn insert_text(
        &mut self,
        parent: NodeId,
        before: Option<NodeId>,
        text: String,
    ) -> Result<usize, ParseError> {
        let (at, distance) = self.slot(parent, before);
        let previous = at
            .checked_sub(1)
            .map(|at| self.nodes[parent.index].children[at]);
        if let Some(id) = previous
            && let NodeKind::Text(known) = &mut self.nodes[id.index].kind
            // Dropped tags must not build a node larger than one token.
            && known.len() + text.len() <= MAX_TOKEN
        {
            known.push_str(&text);
            return Ok(distance);
        }
        self.insert_new(parent, before, NodeKind::Text(text))
            .map(|(_, distance)| distance)
    }

    /// Add the attributes of a repeated `html` or `body` tag. Those already
    /// present win.
    pub(in crate::html) fn merge_attributes(
        &mut self,
        id: NodeId,
        more: BTreeMap<String, String>,
    ) -> Result<(), ParseError> {
        let NodeKind::Element { attributes, .. } = &mut self.nodes[id.index].kind else {
            return Ok(());
        };
        for (name, value) in more {
            attributes.entry(name).or_insert(value);
        }
        // Repeated tags must not exceed what a single tag may carry.
        if attributes.len() > MAX_ATTRIBUTES {
            return Err(ParseError::Limit("attributes"));
        }
        Ok(())
    }
}
