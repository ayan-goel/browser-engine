pub(super) mod inline;
use super::{
    MAX_TOKEN, ParseError,
    references::{Place, expand},
};
use std::collections::BTreeMap;

type Attributes = BTreeMap<String, String>;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Token {
    Start(String, Attributes),
    End(String),
    Text(String),
    Comment(String),
    Doctype(String),
    Eof,
}

pub(super) struct Tokens<'a> {
    rest: &'a str,
    raw: Option<String>,
    self_closing: bool,
    /// `<![CDATA[` only has a meaning inside foreign content.
    cdata: bool,
}

// Every character with meaning inside a tag is ASCII. Scanning bytes finds
// the same boundaries as scanning characters without decoding each one.
fn space(c: u8) -> bool {
    matches!(c, b'\t' | b'\n' | b'\x0c' | b'\r' | b' ')
}

fn delimiter(c: u8) -> bool {
    space(c) || matches!(c, b'/' | b'>')
}

fn skip(rest: &str, ignored: impl Fn(u8) -> bool) -> &str {
    let start = rest.bytes().position(|c| !ignored(c));
    &rest[start.unwrap_or(rest.len())..]
}

/// The next byte that can open markup or be text, in one pass.
fn markup(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut start = 0;
    while let Some(at) = bytes[start..].iter().position(|&c| c == b'<') {
        if is_markup(&rest[start + at..]) {
            return start + at;
        }
        start += at + 1;
    }
    bytes.len()
}

fn is_markup(rest: &str) -> bool {
    let bytes = rest.as_bytes();
    matches!(bytes.get(1), Some(b'!' | b'?'))
        || bytes
            .get(1 + usize::from(bytes.get(1) == Some(&b'/')))
            .is_some_and(u8::is_ascii_alphabetic)
}

impl<'a> Tokens<'a> {
    pub(super) fn new(rest: &'a str) -> Self {
        Self {
            rest,
            raw: None,
            self_closing: false,
            cdata: false,
        }
    }

    /// Whether the last start tag ended in `/>`. HTML elements ignore it.
    pub(super) fn self_closing(&self) -> bool {
        self.self_closing
    }

    /// Say whether the open element is foreign, after each token. A foreign
    /// `title` or `style` holds ordinary markup, not raw text.
    pub(super) fn set_foreign(&mut self, foreign: bool) {
        self.cdata = foreign;
        if foreign {
            self.raw = None;
        }
    }

    pub(super) fn next(&mut self) -> Result<Token, ParseError> {
        if let Some(name) = self.raw.take() {
            // A tag-like string inside script/style cannot create visible
            // nodes. Only this element's matching end tag exits raw mode.
            let end = self
                .rest
                .match_indices("</")
                // Nothing ends `plaintext` but the input.
                .filter(|_| name != "plaintext")
                .find_map(|(i, _)| {
                    let tag = &self.rest[i + 2..];
                    let (prefix, tail) = tag.split_at_checked(name.len())?;
                    (prefix.eq_ignore_ascii_case(&name)
                        && tail.bytes().next().is_some_and(delimiter))
                    .then_some(i)
                })
                .unwrap_or(self.rest.len());
            if end != 0 {
                let text = self.take(end)?;
                return Ok(Token::Text(
                    if matches!(name.as_str(), "title" | "textarea") {
                        expand(text, Place::Text)
                    } else {
                        text.to_owned()
                    },
                ));
            }
        }
        if self.rest.is_empty() {
            return Ok(Token::Eof);
        }
        let end = markup(self.rest);
        if end != 0 {
            return Ok(Token::Text(expand(self.take(end)?, Place::Text)));
        }
        if self.rest.starts_with("<!--") {
            let (text, count) = match self.rest[4..].split_once("-->") {
                Some((text, _)) => (text, text.len() + 7),
                None => (&self.rest[4..], self.rest.len()),
            };
            self.take(count)?;
            return Ok(Token::Comment(text.to_owned()));
        }
        if self.cdata && self.rest.starts_with("<![CDATA[") {
            let (length, count) = match self.rest[9..].find("]]>") {
                Some(length) => (length, length + 12),
                None => (self.rest.len() - 9, self.rest.len()),
            };
            return Ok(Token::Text(self.take(count)?[9..9 + length].to_owned()));
        }
        if self.rest.starts_with("<!") || self.rest.starts_with("<?") {
            let end = self.rest.find('>').map_or(self.rest.len(), |i| i + 1);
            let content = self.take(end)?[2..].trim_end_matches('>');
            if content
                .get(..7)
                .is_some_and(|s| s.eq_ignore_ascii_case("doctype"))
            {
                return Ok(Token::Doctype(content[7..].trim().to_owned()));
            }
            return Ok(Token::Comment(content.to_owned()));
        }
        self.tag()
    }

    fn take(&mut self, bytes: usize) -> Result<&'a str, ParseError> {
        // Check the source span before allocating owned strings. Otherwise
        // a single malformed tag or comment could exhaust the token budget.
        if bytes > MAX_TOKEN {
            return Err(ParseError::Limit("token bytes"));
        }
        let (prefix, rest) = self.rest.split_at(bytes);
        self.rest = rest;
        Ok(prefix)
    }

    fn tag(&mut self) -> Result<Token, ParseError> {
        let closing = self.rest.starts_with("</");
        let mut rest = &self.rest[if closing { 2 } else { 1 }..];
        let name = until(&mut rest, delimiter);
        let mut attributes = Attributes::new();
        let mut count = 0;
        loop {
            let before = rest;
            rest = skip(rest, |c| space(c) || c == b'/');
            self.self_closing = before[..before.len() - rest.len()].ends_with('/');
            if rest.is_empty() || rest.starts_with('>') {
                break;
            }
            // Include duplicates in the work budget even though the first
            // occurrence wins. Always consume one character on malformed input.
            count += 1;
            if count > super::MAX_ATTRIBUTES {
                return Err(ParseError::Limit("attributes"));
            }
            let key = until(&mut rest, |c| delimiter(c) || c == b'=');
            if key.is_empty() {
                // Only a leading '=' stops an empty key here.
                rest = &rest[1..];
                continue;
            }
            rest = skip(rest, space);
            let value = if let Some(tail) = rest.strip_prefix('=') {
                rest = skip(tail, space);
                attribute(&mut rest)
            } else {
                ""
            };
            if self.rest.len() - rest.len() > MAX_TOKEN {
                return Err(ParseError::Limit("token bytes"));
            }
            attributes
                .entry(key.to_ascii_lowercase())
                .or_insert_with(|| expand(value, Place::Attribute));
        }
        self.take(self.rest.len() - rest.len() + usize::from(!rest.is_empty()))?;
        if rest.is_empty() {
            return Ok(Token::Eof);
        }
        let name = name.to_ascii_lowercase();
        if closing {
            return Ok(Token::End(name));
        }
        if matches!(
            name.as_str(),
            "style"
                | "script"
                | "title"
                | "textarea"
                | "iframe"
                | "noembed"
                | "noframes"
                | "xmp"
                | "plaintext"
        ) {
            self.raw = Some(name.clone());
        }
        Ok(Token::Start(name, attributes))
    }
}

fn until<'a>(rest: &mut &'a str, stop: impl Fn(u8) -> bool) -> &'a str {
    let end = rest.bytes().position(stop).unwrap_or(rest.len());
    let (prefix, tail) = rest.split_at(end);
    *rest = tail;
    prefix
}

fn attribute<'a>(rest: &mut &'a str) -> &'a str {
    if let Some(quote @ (b'\'' | b'"')) = rest.bytes().next() {
        *rest = &rest[1..];
        let value = until(rest, |c| c == quote);
        *rest = rest.get(1..).unwrap_or("");
        value
    } else {
        until(rest, |c| space(c) || c == b'>')
    }
}
