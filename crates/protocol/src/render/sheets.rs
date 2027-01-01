//! The linked sheets one pass may read, charged against one allowance.
use super::Preamble;
use crate::{Grammar, Resource};
use engine::map::HashSet;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

/// Repeated references can expand a small packet into many copies of parsed
/// rules. A fixture pays for every use. The packet already bounds the sheets
/// of a public page together, so there only a repeated use counts.
pub(super) struct Sheets<'a> {
    resources: &'a BTreeMap<String, Resource>,
    /// Sheets of a public page whose addresses had to change.
    moved: BTreeMap<&'a str, String>,
    /// Files that are not what the page described. They style nothing.
    wrong: BTreeSet<&'a str>,
    preamble: Option<&'a Preamble>,
    left: Cell<usize>,
    used: RefCell<HashSet<String>>,
    refused: Cell<bool>,
}

impl<'a> Sheets<'a> {
    pub fn new(
        grammar: Grammar,
        resources: &'a BTreeMap<String, Resource>,
        preamble: Option<&'a Preamble>,
    ) -> Self {
        let mut spare = grammar.sheet();
        let mut wrong = BTreeSet::new();
        let sheets = resources.iter().filter_map(|(name, resource)| {
            let Resource::Sheet(css) = resource else {
                return None;
            };
            // INVARIANT: Judge the file as it came. Moving an address in it
            // changes the text, so no later step could still tell.
            if preamble.is_some_and(|page| !page.accepts(name, css)) {
                wrong.insert(name.as_str());
                return None;
            }
            Some((name.as_str(), relocate(name, css, &mut spare)?))
        });
        let moved = preamble.map(|_| sheets.collect()).unwrap_or_default();
        Self {
            moved,
            wrong,
            resources,
            preamble,
            left: Cell::new(grammar.sheet()),
            used: Default::default(),
            refused: Cell::new(false),
        }
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        let name = match self.preamble {
            Some(preamble) => &preamble.name(name),
            None => name,
        };
        let Resource::Sheet(css) = self.resources.get(name)? else {
            return None;
        };
        if self.wrong.contains(name) {
            return None;
        }
        let css = self.moved.get(name).unwrap_or(css);
        if self.preamble.is_some() && self.used.borrow_mut().insert(name.to_owned()) {
            return Some(css);
        }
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

/// Addresses in a sheet are relative to the sheet. Only this side knows its
/// name, so spell them relative to the document before the engine reads any.
fn relocate(name: &str, css: &str, spare: &mut usize) -> Option<String> {
    let path = name.split(['?', '#']).next().unwrap_or(name);
    let folder = &path[..path.rfind('/')? + 1];
    let mut out = String::new();
    let mut rest = css;
    // An import may quote its address without the function. Imports come
    // before every rule.
    let head = css.find('{').unwrap_or(css.len());
    loop {
        let left = head.saturating_sub(css.len() - rest.len());
        let quoted = rest.get(..left).and_then(|head| head.find("@import"));
        let Some(at) = [rest.find("url(").map(|at| at + 4), quoted.map(|at| at + 7)]
            .into_iter()
            .flatten()
            .min()
        else {
            break;
        };
        let (before, tail) = rest.split_at(at);
        if before.ends_with("@import") && !tail.trim_start().starts_with(['"', '\'']) {
            out.push_str(before);
            rest = tail;
            continue;
        }
        let open = tail.len() - tail.trim_start().len();
        let quote = usize::from(tail[open..].starts_with(['"', '\'']));
        let (space, address) = tail.split_at(open + quote);
        out.push_str(before);
        out.push_str(space);
        rest = address;
        // A full address, one from the root or one inside this document.
        let end = address.find([':', '/', '?', '#', ')', '"', '\'', '\\']);
        let first = end.map(|end| &address[end..]);
        let whole = address.starts_with(['/', '#'])
            || first.is_none_or(|rest| rest.starts_with(':') || end == Some(0));
        if whole {
            continue;
        }
        // Many short addresses under a long name could multiply the text.
        *spare = spare.checked_sub(folder.len())?;
        out.push_str(folder);
    }
    if out.is_empty() {
        return None;
    }
    out.push_str(rest);
    Some(out)
}

#[cfg(test)]
#[test]
fn only_repeated_sheets_of_a_page_are_charged() {
    let (_, preamble) = super::page_document(b"<p>x").unwrap();
    let css = " ".repeat(Grammar::Page.sheet() * 3 / 4);
    let names = ["/a.css", "/b.css"];
    let resources = names
        .map(|name| (name.to_owned(), Resource::Sheet(css.clone())))
        .into();
    let sheets = Sheets::new(Grammar::Page, &resources, Some(&preamble));
    // The packet already carried both. Further copies share one allowance.
    let seen = ["/a.css", "/b.css", "/a.css", "/b.css"].map(|name| sheets.get(name).is_some());
    assert_eq!(seen, [true, true, true, false]);
}

#[cfg(test)]
#[test]
fn addresses_in_a_sheet_become_relative_to_the_document() {
    let css = "a{b:url(x.png)}c{d:url( '../y.png' )}e{f:url(\"/z\")}\
        g{h:url(data:,a)}i{j:url(https://a.test/x)}k{l:url(#m)}n{o:url()}";
    let moved = relocate("s/a/t.css?v=/9", css, &mut 100).unwrap();
    assert_eq!(
        moved,
        "a{b:url(s/a/x.png)}c{d:url( 's/a/../y.png' )}e{f:url(\"/z\")}\
        g{h:url(data:,a)}i{j:url(https://a.test/x)}k{l:url(#m)}n{o:url()}"
    );
    let css = "@import 'b.css';@import \"/c\" print;@import url(d.css);";
    assert_eq!(
        relocate("s/t.css", css, &mut 100).unwrap(),
        "@import 's/b.css';@import \"/c\" print;@import url(s/d.css);"
    );
    assert_eq!(relocate("t.css", css, &mut 100), None);
    assert_eq!(relocate("/t/a.css", "p{}", &mut 100), None);
    assert_eq!(relocate("long/t.css", css, &mut 9), None);
}

#[cfg(test)]
#[test]
fn a_described_sheet_is_judged_before_its_addresses_move() {
    let page = "<base href=/d/><body><link rel=stylesheet href=s/a.css integrity='sha256-9+MhNz/Lb7Ph3JyzNjve+/iC7aAYPFdb+YXkTVymSR4='>";
    let (_, preamble) = super::page_document(page.as_bytes()).unwrap();
    let name = preamble.name("s/a.css");
    for (css, applies) in [("a{b:url(x.png)}", true), ("a{b:url(y.png)}", false)] {
        let resources = [(name.clone(), Resource::Sheet(css.to_owned()))].into();
        let sheets = Sheets::new(Grammar::Page, &resources, Some(&preamble));
        let text = sheets.get("s/a.css");
        assert_eq!(text.is_some(), applies);
        assert!(text.is_none_or(|text| text != css && text.contains("x.png")));
    }
}
