use super::{BTreeMap, Document, Node, NodeId, NodeKind};
use crate::html::{MAX_ATTRIBUTES, MAX_DEPTH};

#[derive(Debug, PartialEq, Eq)]
pub enum EditError {
    Stale,
    NotElement,
    InvalidName,
    Cycle,
    Limit,
}

fn name_allowed(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':'))
}

impl Document {
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    fn element(&self, id: NodeId) -> Result<&Node, EditError> {
        let node = self.get(id).ok_or(EditError::Stale)?;
        if !matches!(node.kind, NodeKind::Element { .. }) {
            return Err(EditError::NotElement);
        }
        Ok(node)
    }

    fn check_bytes(&self, bytes: usize) -> Result<(), EditError> {
        // A script can keep detached subtrees alive. Bound cumulative writes
        // even when an edit replaces or removes previously charged content.
        if bytes > (1 << 20) - self.edit_bytes {
            return Err(EditError::Limit);
        }
        Ok(())
    }

    pub fn create_element(&mut self, name: &str) -> Result<NodeId, EditError> {
        self.check_bytes(name.len())?;
        if !name_allowed(name) {
            return Err(EditError::InvalidName);
        }
        let id = self
            .allocate(NodeKind::Element {
                name: name.to_ascii_lowercase(),
                attributes: BTreeMap::new(),
            })
            .ok_or(EditError::Limit)?;
        self.edit_bytes += name.len();
        Ok(id)
    }

    pub fn set_attribute(&mut self, id: NodeId, name: &str, value: &str) -> Result<(), EditError> {
        let bytes = name.len().saturating_add(value.len());
        self.check_bytes(bytes)?;
        if !name_allowed(name) {
            return Err(EditError::InvalidName);
        }
        self.get(id).ok_or(EditError::Stale)?;
        let NodeKind::Element { attributes, .. } = &mut self.nodes[id.index].kind else {
            return Err(EditError::NotElement);
        };
        let name = name.to_ascii_lowercase();
        if attributes.len() >= MAX_ATTRIBUTES && !attributes.contains_key(&name) {
            return Err(EditError::Limit);
        }
        attributes.insert(name, value.to_owned());
        self.edit_bytes += bytes;
        self.dirty = true;
        Ok(())
    }

    pub fn set_text_content(&mut self, id: NodeId, text: &str) -> Result<(), EditError> {
        self.element(id)?;
        self.check_bytes(text.len())?;
        // Reserve the replacement first so failure leaves both sides intact.
        let replacement = if text.is_empty() {
            None
        } else {
            Some(
                self.allocate(NodeKind::Text(text.to_owned()))
                    .ok_or(EditError::Limit)?,
            )
        };
        for child in std::mem::take(&mut self.nodes[id.index].children) {
            self.nodes[child.index].parent = None;
        }
        if let Some(child) = replacement {
            self.attach(id, child);
        }
        self.edit_bytes += text.len();
        self.dirty = true;
        Ok(())
    }

    pub fn remove(&mut self, id: NodeId) -> Result<(), EditError> {
        if let Some(parent) = self.element(id)?.parent {
            self.nodes[parent.index]
                .children
                .retain(|child| *child != id);
            self.nodes[id.index].parent = None;
            self.dirty = true;
        }
        Ok(())
    }

    pub fn append_child(&mut self, parent: NodeId, child: NodeId) -> Result<(), EditError> {
        self.element(parent)?;
        self.element(child)?;
        // INVARIANT: check the entire proposed path before detaching anything.
        // Match parser depth by excluding the document and non-element leaves.
        let mut depth = 0;
        let mut ancestor = Some(parent);
        while let Some(id) = ancestor {
            if id == child {
                return Err(EditError::Cycle);
            }
            let node = &self.nodes[id.index];
            depth += usize::from(matches!(node.kind, NodeKind::Element { .. }));
            ancestor = node.parent;
        }
        let mut stack = vec![(child, depth + 1)];
        while let Some((id, depth)) = stack.pop() {
            let node = &self.nodes[id.index];
            if matches!(node.kind, NodeKind::Element { .. }) {
                if depth > MAX_DEPTH {
                    return Err(EditError::Limit);
                }
                stack.extend(node.children.iter().map(|id| (*id, depth + 1)));
            }
        }
        self.remove(child)?;
        self.attach(parent, child);
        self.dirty = true;
        Ok(())
    }
}
