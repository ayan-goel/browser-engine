use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use super::ParseError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId {
    generation: u64,
    index: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum NodeKind {
    Document,
    Element {
        name: String,
        attributes: BTreeMap<String, String>,
    },
    Text(String),
    Comment(String),
    Doctype(String),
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
            nodes: vec![Node {
                kind: NodeKind::Document,
                children: Vec::new(),
                parent: None,
            }],
        })
    }

    pub fn root(&self) -> NodeId {
        NodeId {
            generation: self.generation,
            index: 0,
        }
    }

    pub fn get(&self, id: NodeId) -> Option<&Node> {
        if self.generation != id.generation {
            return None;
        }
        self.nodes.get(id.index)
    }

    pub(super) fn append(&mut self, parent: NodeId, kind: NodeKind) -> Result<NodeId, ParseError> {
        // Only fresh children can be attached. This preserves acyclicity and
        // caps arena growth even for a flat stream of tiny tags.
        if self.nodes.len() >= 100_000 {
            return Err(ParseError::Limit("nodes"));
        }
        assert!(
            self.get(parent).is_some(),
            "parent must belong to this builder"
        );
        let id = NodeId {
            generation: self.generation,
            index: self.nodes.len(),
        };
        self.nodes.push(Node {
            kind,
            children: Vec::new(),
            parent: Some(parent),
        });
        self.nodes[parent.index].children.push(id);
        Ok(id)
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
