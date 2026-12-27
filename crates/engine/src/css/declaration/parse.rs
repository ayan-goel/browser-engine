use super::{Custom, Declaration, Property, Template, Value, property};
use crate::css::quirks;
use crate::css::token::{
    Token::{self, *},
    tokenize, trim,
};
use crate::css::typography::{Faces, TextProperty};

fn value<'a>(name: &'a str, values: &[Token<'a>], faces: &Faces) -> Option<Value<'a>> {
    if name.starts_with("--") || name.contains('\\') {
        return Custom::parse(name, values).map(Value::Custom);
    }
    let key = name.to_ascii_lowercase();
    if let Some(parsed) = property(&key, values)
        .or_else(|| TextProperty::parse(&key, values, faces).map(Property::Text))
    {
        return Some(Value::Ready(parsed));
    }
    if faces.1
        && let Some(parsed) = quirks::rewrite(&key, values, |values| {
            property(&key, values)
                .or_else(|| TextProperty::parse(&key, values, faces).map(Property::Text))
        })
    {
        return Some(Value::Ready(parsed));
    }
    // Validate the actual property name, including its side. A prefix
    // match could otherwise admit an unknown longhand with no unset
    // fallback when substitution fails.
    if !values.iter().any(|t| matches!(t, Function(..) | Group(_))) {
        return None;
    }
    match property(&key, &[Name("unset")])? {
        Property::Color(_)
        | Property::Background(_)
        | Property::Border(_)
        | Property::Radius(_)
        | Property::Dimension(_)
        | Property::Sticky(crate::css::sticky::Property::Insets(_))
        | Property::Limit(_)
        | Property::Flex(_)
        | Property::Grid(_)
        | Property::Content(_)
        | Property::Extra(_)
        | Property::Decoration(_)
        | Property::Sizing(_) => {}
        _ => return None,
    }
    let template = Template::parse(values)?;
    template
        .has_variables()
        .then_some(Value::Pending(key, template))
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
            // Nested at-rules end at their block even without a semicolon.
            while matches!(part.first(), Some(Delim('@'))) {
                let end = part.iter().position(|t| matches!(t, Block(_)))?;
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
