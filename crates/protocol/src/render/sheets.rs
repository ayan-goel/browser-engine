//! The linked sheets one pass may read, charged against one allowance.
use super::Preamble;
use crate::{Grammar, Resource};
use std::cell::Cell;
use std::collections::BTreeMap;

/// Repeated references can expand a small packet into many copies of parsed
/// rules, so every use counts, not every file.
pub(super) struct Sheets<'a> {
    resources: &'a BTreeMap<String, Resource>,
    preamble: Option<&'a Preamble>,
    left: Cell<usize>,
    refused: Cell<bool>,
}

impl<'a> Sheets<'a> {
    pub fn new(
        grammar: Grammar,
        resources: &'a BTreeMap<String, Resource>,
        preamble: Option<&'a Preamble>,
    ) -> Self {
        Self {
            resources,
            preamble,
            left: Cell::new(grammar.sheet()),
            refused: Cell::new(false),
        }
    }

    pub fn get(&self, name: &str) -> Option<&'a str> {
        let resource = match self.preamble {
            Some(preamble) => self.resources.get(&preamble.name(name)),
            None => self.resources.get(name),
        };
        let Resource::Sheet(css) = resource? else {
            return None;
        };
        let left = self.left.get().checked_sub(css.len());
        self.refused.set(self.refused.get() || left.is_none());
        self.left.set(left?);
        Some(css)
    }

    /// A fixture fails as a whole. A public page loses only the rules that
    /// did not fit, since a page without them is still a page.
    pub fn complete(&self) -> bool {
        self.preamble.is_some() || !self.refused.get()
    }
}
