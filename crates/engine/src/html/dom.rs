use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{ParseError, Quirks};

mod build;
mod fold;
mod mutation;
mod overlay;
pub use mutation::EditError;
pub(crate) use overlay::{Insertion, Overlay};

const LABEL_WORDS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId {
    generation: u64,
    index: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Document,
    Element {
        name: String,
        attributes: BTreeMap<String, String>,
    },
    /// An element inside `svg` or `math` that has no box. Its own kind keeps
    /// it from passing for the HTML element of the same name.
    Foreign {
        name: String,
        attributes: BTreeMap<String, String>,
    },
    Text(String),
    Comment(String),
    Doctype(String),
}

impl NodeKind {
    /// Whether the node counts toward the depth of the tree.
    pub(crate) fn nests(&self) -> bool {
        matches!(self, Self::Element { .. } | Self::Foreign { .. })
    }
}

#[derive(Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub children: Vec<NodeId>,
    pub parent: Option<NodeId>,
}

#[derive(Debug)]
pub struct Document {
    generation: u64,
    nodes: Vec<Node>,
    edit_bytes: usize,
    dirty: bool,
    quirks: Quirks,
    folded: bool,
}

impl Document {
    pub(super) fn new() -> Result<Self, ParseError> {
        // INVARIANT: a document identity never wraps into a previous generation.
        // Relaxed ordering suffices because no tree data crosses this atomic.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let generation = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| ParseError::Limit("document identities"))?;
        Ok(Self {
            generation,
            edit_bytes: 0,
            dirty: true,
            quirks: Quirks::No,
            nodes: vec![Node {
                kind: NodeKind::Document,
                children: Vec::new(),
                parent: None,
            }],
            folded: false,
        })
    }

    pub fn root(&self) -> NodeId {
        NodeId {
            generation: self.generation,
            index: 0,
        }
    }

    /// The mode that the document type selected.
    pub fn quirks(&self) -> Quirks {
        self.quirks
    }

    /// Text for a reader who cannot see a drawing: its first `title`.
    pub fn label(&self, id: NodeId) -> Option<String> {
        let node = self.get(id)?;
        if !matches!(&node.kind, NodeKind::Element { name, .. } if name == "svg") {
            return None;
        }
        let title = node.children.iter().find_map(|&id| {
            let node = self.get(id)?;
            matches!(&node.kind, NodeKind::Foreign { name, .. } if name == "title").then_some(node)
        })?;
        let words = title
            .children
            .iter()
            .filter_map(|&id| match &self.get(id)?.kind {
                NodeKind::Text(text) => Some(text.split_ascii_whitespace()),
                _ => None,
            });
        // A label is a phrase. The bound keeps one from filling a report.
        let mut label = String::new();
        for word in words.flatten().take(LABEL_WORDS) {
            if !label.is_empty() {
                label.push(' ');
            }
            label.extend(word.chars().take(LABEL_WORDS));
        }
        (!label.is_empty()).then_some(label)
    }

    pub fn get(&self, id: NodeId) -> Option<&Node> {
        if self.generation != id.generation {
            return None;
        }
        self.nodes.get(id.index)
    }

    #[cfg(test)]
    fn append(&mut self, parent: NodeId, kind: NodeKind) -> Result<NodeId, ParseError> {
        let id = self.allocate(kind).ok_or(ParseError::Limit("nodes"))?;
        self.attach(parent, id);
        Ok(id)
    }

    pub(super) fn allocate(&mut self, kind: NodeKind) -> Option<NodeId> {
        // Detached nodes retain their indices and still consume arena slots.
        if self.nodes.len() >= 100_000 {
            return None;
        }
        let id = NodeId {
            generation: self.generation,
            index: self.nodes.len(),
        };
        self.nodes.push(Node {
            kind,
            children: Vec::new(),
            parent: None,
        });
        Some(id)
    }

    fn attach(&mut self, parent: NodeId, child: NodeId) {
        debug_assert!(self.get(parent).is_some());
        debug_assert!(self.get(child).unwrap().parent.is_none());
        self.nodes[child.index].parent = Some(parent);
        self.nodes[parent.index].children.push(child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_never_cross_documents() {
        let mut first = Document::new().unwrap();
        let root = first.root();
        let child = first.append(root, NodeKind::Text("first".into())).unwrap();
        assert_eq!(first.get(root).unwrap().children, [child]);
        assert_eq!(first.get(child).unwrap().parent, Some(root));
        let mut other = Document::new().unwrap();
        other
            .append(other.root(), NodeKind::Text("second".into()))
            .unwrap();
        assert!(other.get(child).is_none());
        assert!(first.get(other.root()).is_none());
    }
}

#[cfg(test)]
mod edits;
