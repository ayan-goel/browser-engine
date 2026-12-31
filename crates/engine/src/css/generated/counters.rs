//! Counter operations and their scopes, resolved once in document order.
use super::{Boxes, text::Piece};
use crate::css::{
    Computed, Display,
    token::Token::{self, *},
};
use crate::html::{Document, NodeId, NodeKind};
use crate::map::HashMap;
use std::rc::Rc;

// Bound one declaration and the instances any lookup can scan.
const MAX_NAMES: usize = 8;
const MAX_ACTIVE: usize = 64;

pub(super) type List = Rc<[(Rc<str>, i32)]>;

#[derive(Default)]
pub(super) struct Ops {
    pub reset: Option<List>,
    pub increment: Option<List>,
}

impl Ops {
    pub fn is_empty(&self) -> bool {
        self.reset.is_none() && self.increment.is_none()
    }
}

/// A plain counter name. The implicit list counter has its own numbering,
/// which this subset does not connect to `counter()`.
pub(super) fn name<'a>(token: &Token<'a>) -> Option<&'a str> {
    let Name(name) = token else { return None };
    let reserved = [
        "none",
        "initial",
        "inherit",
        "unset",
        "revert",
        "revert-layer",
        "default",
        "list-item",
    ];
    (name.len() <= 128 && !reserved.iter().any(|r| name.eq_ignore_ascii_case(r))).then_some(name)
}

pub(super) fn parse(tokens: &[Token<'_>], fallback: i32) -> Option<Option<List>> {
    if let [Name(word)] = tokens
        && word.eq_ignore_ascii_case("none")
    {
        return Some(None);
    }
    let mut list: Vec<(Rc<str>, i32)> = Vec::new();
    // Two numbers after one name are invalid, so a name must take the slot.
    let mut open = false;
    for token in tokens.iter().filter(|t| **t != Space) {
        if let Number(n, "") = token {
            let limits = f64::from(i32::MIN)..=f64::from(i32::MAX);
            if !std::mem::take(&mut open) || n.fract() != 0. || !limits.contains(n) {
                return None;
            }
            list.last_mut()?.1 = *n as i32;
        } else {
            if list.len() == MAX_NAMES {
                return None;
            }
            list.push((name(token)?.into(), fallback));
            open = true;
        }
    }
    (!list.is_empty()).then(|| Some(list.into()))
}

struct Instance<'a> {
    name: &'a str,
    depth: usize,
    value: i32,
}

/// Innermost instances last. A box at some depth ends every deeper one,
/// while an instance from an earlier sibling stays in scope.
#[derive(Default)]
struct Scopes<'a>(Vec<Instance<'a>>);

impl<'a> Scopes<'a> {
    fn enter(&mut self, depth: usize, ops: &'a Ops) {
        while self.0.last().is_some_and(|i| i.depth > depth) {
            self.0.pop();
        }
        for (name, value) in ops.reset.iter().flat_map(|list| list.iter()) {
            let sibling = self
                .0
                .iter_mut()
                .rev()
                .take_while(|i| i.depth == depth)
                .find(|i| i.name == &**name);
            match sibling {
                Some(instance) => instance.value = *value,
                None => self.open(name, depth, *value),
            }
        }
        for (name, by) in ops.increment.iter().flat_map(|list| list.iter()) {
            match self.0.iter_mut().rev().find(|i| i.name == &**name) {
                Some(instance) => instance.value = instance.value.saturating_add(*by),
                None => self.open(name, depth, *by),
            }
        }
    }

    fn open(&mut self, name: &'a str, depth: usize, value: i32) {
        if self.0.len() < MAX_ACTIVE {
            self.0.push(Instance { name, depth, value });
        }
    }

    fn value(&self, name: &str) -> i32 {
        let found = self.0.iter().rev().find(|i| i.name == name);
        found.map_or(0, |i| i.value)
    }
}

/// Values of every `counter()` piece, by box. Empty unless one is used.
pub(super) fn resolve(
    doc: &Document,
    styles: &HashMap<NodeId, Computed>,
    boxes: &Boxes,
) -> HashMap<usize, Vec<i32>> {
    let mut values = HashMap::default();
    let uses = |piece: &Piece| matches!(piece, Piece::Counter(_));
    if !boxes.list.iter().any(|b| b.source.content.iter().any(uses)) {
        return values;
    }
    // Queue order puts an owner's leading box before its trailing one.
    let mut owners: HashMap<NodeId, [Option<usize>; 2]> = HashMap::default();
    for (index, entry) in boxes.list.iter().enumerate() {
        owners.entry(entry.owner).or_default()[entry.side as usize] = Some(index);
    }
    enum Visit {
        Node(NodeId, usize),
        Box(usize, usize),
    }
    let none = Ops::default();
    let mut scopes = Scopes::default();
    let mut stack = vec![Visit::Node(doc.root(), 0)];
    while let Some(visit) = stack.pop() {
        let (id, depth) = match visit {
            Visit::Node(id, depth) => (id, depth),
            Visit::Box(index, depth) => {
                let entry = &boxes.list[index];
                scopes.enter(depth, &entry.source.ops);
                let numbers = entry.source.content.iter().filter_map(|piece| match piece {
                    Piece::Counter(name) => Some(scopes.value(name)),
                    _ => None,
                });
                values.insert(index, numbers.collect());
                continue;
            }
        };
        let node = doc.get(id).expect("tree owns every child handle");
        if matches!(node.kind, NodeKind::Element { .. }) {
            // An element without a box neither counts nor opens a scope.
            if styles.get(&id).is_none_or(|s| s.display == Display::None) {
                continue;
            }
            scopes.enter(depth, boxes.ops.get(&id).unwrap_or(&none));
        }
        let [before, after] = owners.get(&id).copied().unwrap_or_default();
        stack.extend(after.map(|index| Visit::Box(index, depth + 1)));
        let children = node.children.iter().rev();
        stack.extend(children.map(|&child| Visit::Node(child, depth + 1)));
        stack.extend(before.map(|index| Visit::Box(index, depth + 1)));
    }
    values
}
