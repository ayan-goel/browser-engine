//! A document as layout sees it, with generated boxes among the children.
//! The document itself never changes, so scripts, selectors, titles and
//! resource discovery cannot observe a generated node.
use super::{BTreeMap, Document, Node, NodeId, NodeKind};
use std::collections::HashMap;

/// One generated element and its text.
pub(crate) struct Insertion<'a> {
    pub id: NodeId,
    pub owner: NodeId,
    pub after: bool,
    pub text: &'a str,
}

pub(crate) struct Overlay<'a> {
    base: &'a Document,
    // Actions belong to real nodes only. Generated content and CSS
    // selectors never see or construct this side table.
    pub targets: Option<&'a HashMap<NodeId, String>>,
    // Owners with a longer child list, then the added nodes in handle order.
    owners: HashMap<usize, Node>,
    added: Vec<Node>,
}

impl Document {
    /// Handle of the nth generated element. Its text takes the next index.
    pub(crate) fn generated(&self, index: usize) -> NodeId {
        NodeId {
            generation: self.generation,
            index: self.nodes.len() + 2 * index,
        }
    }
}

impl<'a> Overlay<'a> {
    pub fn new(base: &'a Document, insertions: &mut [Insertion<'_>]) -> Self {
        let mut overlay = Self {
            base,
            targets: None,
            owners: HashMap::new(),
            added: Vec::new(),
        };
        insertions.sort_unstable_by_key(|entry| entry.id.index);
        // INVARIANT: Handles are only valid for the arena they were computed
        // against. An edit moves its end, so stale boxes are all dropped.
        let current = insertions
            .iter()
            .enumerate()
            .all(|(n, entry)| entry.id == base.generated(n) && base.get(entry.owner).is_some());
        if current {
            for entry in insertions.iter() {
                overlay.insert(entry);
            }
        }
        overlay
    }

    fn insert(&mut self, entry: &Insertion<'_>) {
        let text = NodeId {
            index: entry.id.index + 1,
            ..entry.id
        };
        let owner = self.owners.entry(entry.owner.index).or_insert_with(|| {
            let source = &self.base.nodes[entry.owner.index];
            Node {
                kind: source.kind.clone(),
                children: source.children.clone(),
                parent: source.parent,
            }
        });
        let at = if entry.after { owner.children.len() } else { 0 };
        owner.children.insert(at, entry.id);
        self.added.push(Node {
            kind: NodeKind::Element {
                name: "::generated".into(),
                attributes: BTreeMap::new(),
            },
            // An empty string still makes a box, but contributes no text.
            children: if entry.text.is_empty() {
                Vec::new()
            } else {
                vec![text]
            },
            parent: Some(entry.owner),
        });
        self.added.push(Node {
            kind: NodeKind::Text(entry.text.into()),
            children: Vec::new(),
            parent: Some(entry.id),
        });
    }

    pub fn quirks(&self) -> crate::html::Quirks {
        self.base.quirks()
    }

    pub fn root(&self) -> NodeId {
        self.base.root()
    }

    pub fn get(&self, id: NodeId) -> Option<&Node> {
        // Ordinary documents pay one length check per lookup.
        if self.added.is_empty() {
            return self.base.get(id);
        }
        if id.generation != self.base.generation {
            return None;
        }
        if let Some(index) = id.index.checked_sub(self.base.nodes.len()) {
            return self.added.get(index);
        }
        self.owners.get(&id.index).or_else(|| self.base.get(id))
    }
}
