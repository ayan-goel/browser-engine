use super::super::{keyword, weight};
use super::{
    Face,
    Token::{self, *},
    Typeface, alias, slot, trim,
};
use crate::css::token::tokenize;
use std::borrow::Cow;

pub(super) fn parse(body: &str) -> Option<(String, usize, Face)> {
    // Charge whitespace and comments before the second tokenization.
    // Unsupported descriptors can narrow coverage, so reject the whole rule.
    if body.len() > 1024 {
        return None;
    }
    let (mut family, mut src, mut bold, mut italic) = (None, None, None, None);
    for part in tokenize(body).split(|t| *t == Delim(';')) {
        let part = trim(part);
        if part.is_empty() {
            continue;
        }
        let [Name(name), tail @ ..] = part else {
            return None;
        };
        let [Delim(':'), tail @ ..] = trim(tail) else {
            return None;
        };
        let value = trim(tail);
        match name.to_ascii_lowercase().as_str() {
            "font-family" if family.is_none() => family = Some(alias(value)?.into_owned()),
            "src" if src.is_none() => src = Some(source(value)?),
            "font-weight" if bold.is_none() => bold = Some(weight(value)?),
            "font-style" if italic.is_none() => italic = Some(keyword(value, "italic", "normal")?),
            _ => return None,
        }
    }
    Some((
        family?,
        slot(bold.unwrap_or(false), italic.unwrap_or(false)),
        src?,
    ))
}

/// The family of a rule whose file this engine will not fetch.
pub(super) fn name(body: &str) -> Option<String> {
    tokenize(body)
        .split(|t| *t == Delim(';'))
        .find_map(|part| match trim(part) {
            [Name(name), rest @ ..] if name.eq_ignore_ascii_case("font-family") => {
                match trim(rest) {
                    [Delim(':'), value @ ..] => alias(trim(value)).map(Cow::into_owned),
                    _ => None,
                }
            }
            _ => None,
        })
}

fn source(tokens: &[Token<'_>]) -> Option<Face> {
    let [Function(name, args), tail @ ..] = tokens else {
        return None;
    };
    if !name.eq_ignore_ascii_case("url") {
        return None;
    }
    match trim(tail) {
        [] => {}
        [Function(hint, value)] if hint.eq_ignore_ascii_case("format") => {
            let parts = tokenize(value);
            let [Name(kind) | Quoted(kind)] = trim(&parts) else {
                return None;
            };
            if !kind.eq_ignore_ascii_case("truetype") {
                return None;
            }
        }
        _ => return None,
    }
    // INVARIANT: This is an exact identifier for embedded bytes. Never
    // normalize a path, decode escapes or pass a URL to any resource lookup.
    let raw = args.trim_ascii();
    let path = raw
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(raw);
    let file = path.strip_prefix("bundled/fonts/")?;
    let (family, suffix) = file.split_once('-')?;
    let kind = match family {
        "LiberationMono" => Typeface::Mono,
        "LiberationSerif" => Typeface::Serif,
        _ => return None,
    };
    let (bold, italic) = match suffix {
        "Regular.ttf" => (false, false),
        "Bold.ttf" => (true, false),
        "Italic.ttf" => (false, true),
        "BoldItalic.ttf" => (true, true),
        _ => return None,
    };
    Some(Face { kind, bold, italic })
}
