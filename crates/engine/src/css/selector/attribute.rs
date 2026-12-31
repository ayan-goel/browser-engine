use crate::css::token::{Token::*, tokenize, trim};
use std::collections::BTreeMap;

enum Operator {
    Exact,
    Word,
    Dash,
    Prefix,
    Suffix,
    Contains,
}

struct Comparison<'a> {
    op: Operator,
    value: &'a str,
    insensitive: bool,
}

pub(super) struct Attribute<'a> {
    pub(super) name: String,
    comparison: Option<Comparison<'a>>,
}

impl<'a> Attribute<'a> {
    pub(super) fn parse(body: &'a str) -> Option<Self> {
        // Bound the secondary token buffer and folded key before allocating.
        // Escapes need decoding, even inside strings. Reject the entire arm.
        if body.len() > 512 || body.contains(['\\', '\0']) {
            return None;
        }
        let tokens = tokenize(body);
        let [Name(name), tail @ ..] = trim(&tokens) else {
            return None;
        };
        let name = name.to_ascii_lowercase();
        let (op, rest) = match trim(tail) {
            [] => {
                return Some(Self {
                    name,
                    comparison: None,
                });
            }
            [Delim('='), rest @ ..] => (Operator::Exact, rest),
            [Delim('~'), Delim('='), rest @ ..] => (Operator::Word, rest),
            [Delim('|'), Delim('='), rest @ ..] => (Operator::Dash, rest),
            [Delim('^'), Delim('='), rest @ ..] => (Operator::Prefix, rest),
            [Delim('$'), Delim('='), rest @ ..] => (Operator::Suffix, rest),
            [Delim('*'), Delim('='), rest @ ..] => (Operator::Contains, rest),
            _ => return None,
        };
        let [Name(value) | Quoted(value), flags @ ..] = trim(rest) else {
            return None;
        };
        let insensitive = match trim(flags) {
            [] => html_insensitive(&name),
            [Name(flag)] if flag.eq_ignore_ascii_case("i") => true,
            [Name(flag)] if flag.eq_ignore_ascii_case("s") => false,
            _ => return None,
        };
        Some(Self {
            name,
            comparison: Some(Comparison {
                op,
                value,
                insensitive,
            }),
        })
    }

    pub(super) fn matches(&self, attributes: &BTreeMap<String, String>) -> bool {
        let Some(actual) = attributes.get(&self.name) else {
            return false;
        };
        let Some(test) = &self.comparison else {
            return true;
        };
        let value = test.value;
        let equal = |part: &str| {
            if test.insensitive {
                part.eq_ignore_ascii_case(value)
            } else {
                part == value
            }
        };
        // A byte offset inside a UTF-8 scalar cannot end a matching prefix
        // or start a matching suffix. Never allocate a folded DOM string.
        let prefix = || actual.get(..value.len()).is_some_and(equal);
        match test.op {
            Operator::Exact => equal(actual),
            Operator::Word => actual.split_ascii_whitespace().any(equal),
            Operator::Dash => {
                prefix()
                    && (actual.len() == value.len()
                        || actual.as_bytes().get(value.len()) == Some(&b'-'))
            }
            Operator::Prefix => !value.is_empty() && prefix(),
            Operator::Contains if value.is_empty() => false,
            Operator::Contains if test.insensitive => actual
                .to_ascii_lowercase()
                .contains(&value.to_ascii_lowercase()),
            Operator::Contains => actual.contains(value),
            Operator::Suffix => {
                !value.is_empty()
                    && actual
                        .len()
                        .checked_sub(value.len())
                        .and_then(|start| actual.get(start..))
                        .is_some_and(equal)
            }
        }
    }
}

// HTML's legacy case-insensitive selector list is name-based. In particular
// ARIA and data values do not inherit the casing of enumerated HTML values.
fn html_insensitive(name: &str) -> bool {
    matches!(
        name,
        "accept"
            | "accept-charset"
            | "align"
            | "alink"
            | "axis"
            | "bgcolor"
            | "charset"
            | "checked"
            | "clear"
            | "codetype"
            | "color"
            | "compact"
            | "declare"
            | "defer"
            | "dir"
            | "direction"
            | "disabled"
            | "enctype"
            | "face"
            | "frame"
            | "hreflang"
            | "http-equiv"
            | "lang"
            | "language"
            | "link"
            | "media"
            | "method"
            | "multiple"
            | "nohref"
            | "noresize"
            | "noshade"
            | "nowrap"
            | "readonly"
            | "rel"
            | "rev"
            | "rules"
            | "scope"
            | "scrolling"
            | "selected"
            | "shape"
            | "target"
            | "text"
            | "type"
            | "valign"
            | "valuetype"
            | "vlink"
    )
}
