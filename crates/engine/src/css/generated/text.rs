//! Grammar of `content`. Unsupported pieces reject the whole declaration,
//! so an earlier supported value can still win.
use super::counters;
use crate::css::{
    calc::MAX_BYTES,
    token::{
        Token::{self, *},
        escaped, tokenize, trim,
    },
    variables,
};
use std::rc::Rc;

// One rule can match every element. Bound what each match may copy before
// the document limits in the parent module apply.
const MAX_PIECES: usize = 16;
const MAX_TEXT: usize = 4096;

pub(in crate::css) enum Piece {
    Text(String),
    /// Lowercase name of an attribute on the originating element.
    Attribute(String),
    /// Innermost counter of this name, written in decimal.
    Counter(Rc<str>),
}

pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Option<Rc<[Piece]>>> {
    if let [Name(word)] = tokens
        && ["none", "normal"]
            .iter()
            .any(|name| word.eq_ignore_ascii_case(name))
    {
        return Some(None);
    }
    let mut pieces = Vec::new();
    let mut bytes = 0;
    for token in tokens.iter().filter(|t| **t != Space) {
        let piece = piece(*token)?;
        bytes += match &piece {
            Piece::Text(text) | Piece::Attribute(text) => text.len(),
            Piece::Counter(name) => name.len(),
        };
        if pieces.len() == MAX_PIECES || bytes > MAX_TEXT {
            return None;
        }
        pieces.push(piece);
    }
    (!pieces.is_empty()).then(|| Some(pieces.into()))
}

fn piece(token: Token<'_>) -> Option<Piece> {
    match token {
        Quoted(raw) if raw.len() <= MAX_TEXT => Some(Piece::Text(unescape(raw))),
        Function(name, body) if body.len() <= MAX_BYTES => function(name, &tokenize(body)),
        Expanded(name, args) => function(name, &variables::tokens(args)?),
        _ => None,
    }
}

fn function(name: &str, args: &[Token<'_>]) -> Option<Piece> {
    // Types, fallbacks and namespaces would change the result. Accept only
    // the single-name form, whose missing attribute is an empty string.
    match trim(args) {
        [Name(key)] if escaped::matches(name, "attr") => {
            Some(Piece::Attribute(key.to_ascii_lowercase()))
        }
        [key, rest @ ..] if escaped::matches(name, "counter") && decimal(rest) => {
            Some(Piece::Counter(counters::name(key)?.into()))
        }
        _ => None,
    }
}

/// Only the initial counter style is available. Naming it is allowed.
fn decimal(rest: &[Token<'_>]) -> bool {
    match trim(rest) {
        [] => true,
        [Delim(','), style @ ..] => {
            matches!(trim(style), [Name(s)] if s.eq_ignore_ascii_case("decimal"))
        }
        _ => false,
    }
}

/// Decode CSS Syntax string escapes. The tokenizer already excluded a raw
/// newline, so a backslash before one can only continue the string.
fn unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let tail = &rest[1..];
        if let Some(next) = tail
            .strip_prefix("\r\n")
            .or_else(|| tail.strip_prefix(['\n', '\r', '\x0c']))
        {
            rest = next;
        } else if let Some(c) = escaped::next(&mut rest) {
            out.push(c);
        } else {
            // Only a lone backslash at the end reaches here.
            rest = "";
        }
    }
    // Every consumer passes text through C strings, so NUL cannot survive.
    out.push_str(rest);
    if out.contains('\0') {
        out = out.replace('\0', "\u{fffd}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_decode_escapes_and_line_continuations() {
        for (raw, expected) in [
            ("plain", "plain"),
            ("\\201C", "\u{201c}"),
            ("\\201c x", "\u{201c}x"),
            ("\\00201cx", "\u{201c}x"),
            ("a\\\nb", "ab"),
            ("a\\\r\nb", "ab"),
            ("\\\"\\\\", "\"\\"),
            ("\\a", "\n"),
            ("\\0\\d800\\110000", "\u{fffd}\u{fffd}\u{fffd}"),
            ("é\\é", "éé"),
            ("a\0b", "a\u{fffd}b"),
        ] {
            assert_eq!(unescape(raw), expected, "{raw:?}");
        }
    }
}
