use super::{Custom, Declaration, Property, Template, Value, property};
use crate::css::quirks;
use crate::css::simplify::simplify;
use crate::css::spelling::canonical;
use crate::css::token::{
    Token::{self, *},
    tokenize, trim,
};
use crate::css::typography::{Faces, TextProperty};
use crate::css::variables::tokens;

fn value<'a>(name: &'a str, values: &[Token<'a>], faces: &Faces) -> Option<Value<'a>> {
    if name.starts_with("--") || name.contains('\\') {
        return Custom::parse(name, values).map(|custom| Value::Custom(custom.into()));
    }
    let key = name.to_ascii_lowercase();
    // The exact spelling first, so nothing this engine reads is rewritten.
    read(&key, values, faces).or_else(|| {
        let (key, values) = canonical(&key, values)?;
        read(&key, &values, faces)
    })
}

/// Text needs the page's own font names. Nothing else does.
pub(super) fn any(key: &str, values: &[Token<'_>], faces: &Faces) -> Option<Property> {
    property(key, values).or_else(|| TextProperty::parse(key, values, faces).map(Property::Text))
}

fn read<'a>(key: &str, values: &[Token<'a>], faces: &Faces) -> Option<Value<'a>> {
    let ready = |values: &[Token<'_>]| any(key, values, faces);
    let reduced = simplify(values);
    let shorter = reduced.as_ref().and_then(|parts| tokens(parts));
    // A property that reads its own arithmetic still gets the original.
    if let Some(parsed) = shorter
        .and_then(|values| ready(&values))
        .or_else(|| ready(values))
    {
        return Some(Value::Ready(parsed));
    }
    if faces.1
        && let Some(parsed) = quirks::rewrite(key, values, ready)
    {
        return Some(Value::Ready(parsed));
    }
    // Validate the actual property name, including its side. A prefix
    // match could otherwise admit an unknown longhand with no unset
    // fallback when substitution fails.
    if !values.iter().any(|t| matches!(t, Function(..) | Group(_))) {
        return None;
    }
    ready(&[Name("unset")])?;
    let template = Template::parse(values)?;
    template
        .has_variables()
        .then_some(Value::Pending(key.into(), template))
}

/// Whether this engine has a use for `name: value`.
pub(in crate::css) fn accepts(part: &[Token<'_>], faces: &Faces) -> bool {
    let [Name(name) | EscapedName(name), tail @ ..] = part else {
        return false;
    };
    matches!(trim(tail), [Delim(':'), values @ ..]
        if name.starts_with("--") || value(name, trim(values), faces).is_some())
}

#[cfg(test)]
pub(in crate::css) fn declarations(css: &str) -> Vec<Declaration<'_>> {
    with_faces(css, &Faces::default())
}

pub(in crate::css) fn with_faces<'a>(css: &'a str, faces: &Faces) -> Vec<Declaration<'a>> {
    tokenize(css)
        .split(|t| *t == Delim(';'))
        .filter_map(|part| {
            let mut part = trim(part);
            // A nested rule ends at its block even without a semicolon. A
            // custom property alone may hold a block as its value.
            let custom = matches!(part.first(), Some(Name(n)) if n.starts_with("--"));
            while !custom && let Some(end) = part.iter().position(|t| matches!(t, Block(_))) {
                part = trim(&part[end + 1..]);
            }
            let [Name(name) | EscapedName(name), tail @ ..] = part else {
                return None;
            };
            let [Delim(':'), tail @ ..] = trim(tail) else {
                return None;
            };
            let mut values = trim(tail);
            let mut important = false;
            if let [before @ .., Name(word)] = values
                && word.eq_ignore_ascii_case("important")
                && let [rest @ .., Delim('!')] = trim(before)
            {
                values = trim(rest);
                important = true;
            }
            let value = value(name, values, faces)?;
            Some(Declaration { important, value })
        })
        .collect()
}
