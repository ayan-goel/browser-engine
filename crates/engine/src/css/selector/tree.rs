//! What selectors ask about a document, prepared once for the cascade.
//! Names become small numbers here, so a match compares integers. A name the
//! document never uses has no number, and its selector is dropped unread.
use crate::html::{Document, NodeId, NodeKind, Quirks};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

/// Position in the preorder of elements, counted from one. Zero is none.
pub(in crate::css) type Spot = u32;
pub(in crate::css) type Atom = u32;

/// A multiplicative hash. Fuel already bounds what a hostile page can spend
/// on collisions, and the default hash costs far more in the guest.
#[derive(Default)]
pub(in crate::css) struct Fast(u64);

impl Hasher for Fast {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }

    fn write_u32(&mut self, n: u32) {
        self.0 = (self.0 ^ u64::from(n)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    fn finish(&self) -> u64 {
        // The table reads the low bits for a bucket and the high for a tag.
        self.0 ^ (self.0 >> 29)
    }
}

pub(in crate::css) type Map<K, V> = HashMap<K, V, BuildHasherDefault<Fast>>;

#[derive(Clone, Copy)]
pub(in crate::css) struct Element {
    pub node: NodeId,
    pub parent: Spot,
    pub previous: Spot,
    /// The last element inside this one, or itself.
    pub last: Spot,
    /// One-based place among its element siblings.
    pub index: u32,
    pub name: Atom,
    pub id: Atom,
    classes: (u32, u32),
    /// Marks of every name on an ancestor.
    pub above: u64,
}

pub(in crate::css) struct Tree<'d> {
    pub doc: &'d Document,
    elements: Vec<Element>,
    classes: Vec<Atom>,
    atoms: Map<Cow<'d, str>, Atom>,
    fold: bool,
}

/// Which attribute or name a number came from.
#[derive(Clone, Copy)]
pub(in crate::css) enum Kind {
    Tag,
    Id,
    Class,
}

/// One bit for a name of one kind. Several names may share a bit, so a set
/// bit proves nothing and a clear one proves absence.
pub(super) fn mark(kind: Kind, atom: Atom) -> u64 {
    let hash = (atom * 3 + kind as u32).wrapping_mul(0x9e37_79b1);
    1 << (hash >> 26)
}

impl<'d> Tree<'d> {
    /// `ids` lists every element in preorder.
    pub fn new(doc: &'d Document, ids: &[NodeId]) -> Self {
        let mut tree = Self {
            doc,
            elements: Vec::with_capacity(ids.len()),
            classes: Vec::new(),
            atoms: Map::default(),
            fold: doc.quirks() == Quirks::Full,
        };
        // Ancestors of the current element with their latest child so far.
        let mut open: Vec<(NodeId, Spot, Spot)> = vec![(doc.root(), 0, 0)];
        for &id in ids {
            let node = doc.get(id).expect("the list names live elements");
            let (NodeKind::Element { name, attributes } | NodeKind::Foreign { name, attributes }) =
                &node.kind
            else {
                unreachable!("the list names elements only");
            };
            while open
                .last()
                .is_some_and(|entry| Some(entry.0) != node.parent)
            {
                open.pop();
            }
            let spot = tree.elements.len() as Spot + 1;
            let (_, parent, previous) = open.last_mut().expect("preorder keeps the root");
            let (parent, before) = (*parent, std::mem::replace(previous, spot));
            let element = tree.describe(id, name, attributes, (parent, before));
            tree.elements.push(element);
            open.push((id, spot, 0));
        }
        // Each element closes its parent's range, innermost first.
        for spot in (1..=tree.elements.len()).rev() {
            let Element { parent, last, .. } = tree.elements[spot - 1];
            if parent != 0 {
                let outer = &mut tree.elements[parent as usize - 1].last;
                *outer = (*outer).max(last);
            }
        }
        tree
    }

    fn describe(
        &mut self,
        node: NodeId,
        name: &'d str,
        attributes: &'d BTreeMap<String, String>,
        (parent, previous): (Spot, Spot),
    ) -> Element {
        let name = self.intern(name, false);
        let id = attributes.get("id").map_or(0, |id| self.intern(id, true));
        let start = self.classes.len() as u32;
        for class in attributes
            .get("class")
            .into_iter()
            .flat_map(|list| list.split_ascii_whitespace())
        {
            let atom = self.intern(class, true);
            if !self.classes[start as usize..].contains(&atom) {
                self.classes.push(atom);
            }
        }
        Element {
            node,
            parent,
            previous,
            last: self.elements.len() as Spot + 1,
            index: self.get(previous).map_or(1, |e| e.index + 1),
            name,
            id,
            classes: (start, self.classes.len() as u32),
            above: self.get(parent).map_or(0, |e| e.above | self.marks(e)),
        }
    }

    fn marks(&self, element: &Element) -> u64 {
        let named = mark(Kind::Tag, element.name)
            | if element.id == 0 {
                0
            } else {
                mark(Kind::Id, element.id)
            };
        self.classes(element)
            .iter()
            .fold(named, |marks, class| marks | mark(Kind::Class, *class))
    }

    fn intern(&mut self, name: &'d str, folds: bool) -> Atom {
        let next = self.atoms.len() as Atom + 1;
        *self.atoms.entry(self.folded(name, folds)).or_insert(next)
    }

    /// Quirks mode compares ID and class names without case.
    fn folded<'s>(&self, name: &'s str, folds: bool) -> Cow<'s, str> {
        if folds && self.fold && name.bytes().any(|b| b.is_ascii_uppercase()) {
            return name.to_ascii_lowercase().into();
        }
        name.into()
    }

    /// The number of a name, or nothing if no element carries it.
    pub fn atom(&self, name: &str, kind: Kind) -> Option<Atom> {
        match kind {
            // HTML names are lowercase and selectors ignore case.
            Kind::Tag => self.atoms.get(name.to_ascii_lowercase().as_str()),
            Kind::Id | Kind::Class => self.atoms.get(&*self.folded(name, true)),
        }
        .copied()
    }

    pub fn get(&self, spot: Spot) -> Option<&Element> {
        self.elements.get((spot as usize).wrapping_sub(1))
    }

    pub fn classes(&self, element: &Element) -> &[Atom] {
        &self.classes[element.classes.0 as usize..element.classes.1 as usize]
    }

    pub fn attributes(&self, element: &Element) -> &'d BTreeMap<String, String> {
        match &self.doc.get(element.node).expect("a live element").kind {
            NodeKind::Element { attributes, .. } | NodeKind::Foreign { attributes, .. } => {
                attributes
            }
            _ => unreachable!("the list names elements only"),
        }
    }

    /// The next element sibling, found just past everything inside this one.
    pub fn next(&self, element: &Element) -> Spot {
        let spot = element.last + 1;
        let same = |e: &Element| e.parent == element.parent;
        self.get(spot).filter(|e| same(e)).map_or(0, |_| spot)
    }
}
