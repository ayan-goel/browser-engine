use crate::css::token::{
    Token::{self, *},
    escaped, tokenize, trim,
};
use std::rc::Rc;

use super::{MAX_COMPONENTS, MAX_DEPTH};

/// One piece of a value. A picture written into a sheet can be this long.
const MAX_BYTES: usize = 256 << 10;

#[derive(Debug, PartialEq)]
pub(in crate::css) enum Component<'a> {
    Leaf(Token<'a>),
    Nested(&'a str, Vec<Self>),
    Reference(Rc<str>, Option<Vec<Self>>),
}

pub(in crate::css) fn tokens<'a>(value: &'a [Component<'a>]) -> Option<Vec<Token<'a>>> {
    value
        .iter()
        .map(|part| {
            Some(match part {
                Component::Leaf(token) => *token,
                Component::Nested(name, args) => Expanded(name, args),
                Component::Reference(..) => return None,
            })
        })
        .collect()
}

pub(super) fn name(raw: &str) -> Option<Rc<str>> {
    // Bound allocation and comparison before decoding case-sensitive keys.
    if raw.len() > 128 {
        return None;
    }
    let key = escaped::decode(raw)?;
    (key.starts_with("--") && key.len() > 2).then(|| key.into())
}

pub(in crate::css) struct Template<'a> {
    pub(super) parts: Vec<Component<'a>>,
    pub(super) dependencies: Vec<Rc<str>>,
}

impl<'a> Template<'a> {
    pub(in crate::css) fn parse(input: &[Token<'a>]) -> Option<Self> {
        let mut parser = Parser {
            remaining: MAX_COMPONENTS,
            dependencies: Vec::new(),
        };
        let parts = parser.list(input, 0)?;
        Some(Self {
            parts,
            dependencies: parser.dependencies,
        })
    }

    pub(in crate::css) fn has_variables(&self) -> bool {
        !self.dependencies.is_empty()
    }
}

struct Parser {
    remaining: usize,
    dependencies: Vec<Rc<str>>,
}

impl Parser {
    fn list<'a>(&mut self, input: &[Token<'a>], depth: usize) -> Option<Vec<Component<'a>>> {
        // Bound both the source tree and each secondary scan. The existing
        // tokenizer keeps strings, comments and nested commas opaque.
        if depth > MAX_DEPTH {
            return None;
        }
        self.remaining = self.remaining.checked_sub(input.len())?;
        let mut parts = Vec::new();
        for &token in input {
            let (function, args) = match token {
                // An address is one piece of text, however many colons and
                // slashes it has. No variable inside one means anything.
                Function(name, _) if escaped::matches(name, "url") => {
                    parts.push(Component::Leaf(token));
                    continue;
                }
                Function(function, args) => (function, args),
                Group(args) => ("", args),
                Name(s) | EscapedName(s) | Quoted(s) | Hash(s) | Number(_, s)
                    if s.len() > MAX_BYTES =>
                {
                    return None;
                }
                Invalid | Block(_) | Delim(')' | ']' | '}' | ';' | '!') => {
                    return None;
                }
                _ => {
                    parts.push(Component::Leaf(token));
                    continue;
                }
            };
            if function.len() > MAX_BYTES || args.len() > MAX_BYTES {
                return None;
            }
            let children = tokenize(args);
            let part = if escaped::matches(function, "var") {
                self.reference(trim(&children), depth + 1)?
            } else {
                Component::Nested(function, self.list(&children, depth + 1)?)
            };
            parts.push(part);
        }
        Some(parts)
    }

    fn reference<'a>(&mut self, input: &[Token<'a>], depth: usize) -> Option<Component<'a>> {
        let [Name(raw) | EscapedName(raw), rest @ ..] = input else {
            return None;
        };
        let key = name(raw)?;
        // Even an unused fallback contributes edges to the cycle graph.
        self.dependencies.push(key.clone());
        let fallback = match trim(rest) {
            [] => None,
            [Delim(','), tail @ ..] => Some(self.list(trim(tail), depth)?),
            _ => return None,
        };
        Some(Component::Reference(key, fallback))
    }
}
