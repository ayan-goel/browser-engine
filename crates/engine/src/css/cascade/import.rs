//! `@import`: another sheet in the place of a statement.
use super::media::{self, View};
use crate::css::token::{Token, Token::*, stylesheet, tokenize, trim};

pub(super) struct Import<'a> {
    pub address: &'a str,
    /// The layer it joins, without tokens for an unnamed one.
    pub layer: Option<Vec<Token<'a>>>,
    conditions: Vec<Token<'a>>,
}

impl<'a> Import<'a> {
    /// Read what follows the keyword.
    pub fn parse(tokens: &[Token<'a>]) -> Option<Self> {
        let (first, mut rest) = trim(tokens).split_first()?;
        let address = match first {
            Quoted(s) => s,
            Function(name, body) if name.eq_ignore_ascii_case("url") => {
                match trim(&tokenize(body)) {
                    [Quoted(s)] => s,
                    _ => body.trim_ascii(),
                }
            }
            _ => return None,
        };
        rest = trim(rest);
        let mut layer = None;
        match rest.first() {
            Some(Name(s)) if s.eq_ignore_ascii_case("layer") => layer = Some(Vec::new()),
            Some(Function(s, body)) if s.eq_ignore_ascii_case("layer") => {
                layer = Some(tokenize(body));
            }
            _ => {}
        }
        if layer.is_some() {
            rest = trim(&rest[1..]);
        }
        // A sheet behind a condition that nothing here can judge stays out.
        if matches!(rest.first(), Some(Function(..))) {
            return None;
        }
        (!address.is_empty()).then(|| Self {
            address,
            layer,
            conditions: rest.to_vec(),
        })
    }

    pub fn applies(&self, view: Option<View>) -> bool {
        self.conditions.is_empty()
            || view.is_some_and(|view| media::matches(&self.conditions, view))
    }

    pub fn conditional(&self) -> bool {
        !self.conditions.is_empty()
    }
}

/// The sheets that this one names before its first rule.
fn named(css: &str) -> Vec<Import<'_>> {
    // Most sheets have none. Do not read those twice.
    let head = &css[..css.find('{').unwrap_or(css.len())];
    if !head.contains('@') {
        return Vec::new();
    }
    let tokens = stylesheet(head);
    let statements = tokens.split(|t| *t == Delim(';'));
    statements
        .filter_map(|statement| match trim(statement) {
            [AtKeyword(name), rest @ ..] if name.eq_ignore_ascii_case("import") => {
                Import::parse(rest)
            }
            _ => None,
        })
        .collect()
}

/// Add every sheet that `css` needs, and those that the known ones need.
pub(super) fn follow<'a>(
    css: &'a str,
    linked: &dyn Fn(&str) -> Option<&'a str>,
    view: Option<View>,
    depth: usize,
    found: &mut Vec<&'a str>,
) {
    for import in named(css).into_iter().filter(|import| import.applies(view)) {
        // Each address is read once, so sheets that import each other end.
        if found.contains(&import.address) {
            continue;
        }
        found.push(import.address);
        if depth < media::MAX_DEPTH
            && let Some(css) = linked(import.address)
        {
            follow(css, linked, view, depth + 1, found);
        }
    }
}
