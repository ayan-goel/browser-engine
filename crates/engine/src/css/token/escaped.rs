use super::{name, take};

pub(in crate::css) fn next(source: &mut &str) -> Option<char> {
    let c = source.chars().next()?;
    if name(c) {
        take(source, c.len_utf8());
        return Some(c);
    }
    let rest = source.strip_prefix('\\')?;
    let first = rest.chars().next()?;
    if matches!(first, '\r' | '\n' | '\x0c') {
        return None;
    }
    *source = rest;
    if !first.is_ascii_hexdigit() {
        take(source, first.len_utf8());
        return Some(first);
    }
    // CSS Syntax §4.3.7 consumes at most six hex digits and one following
    // whitespace character. CRLF is a single preprocessed newline.
    let n = source
        .bytes()
        .take(6)
        .take_while(u8::is_ascii_hexdigit)
        .count();
    let value = u32::from_str_radix(take(source, n), 16).ok()?;
    if source.starts_with("\r\n") {
        take(source, 2);
    } else if source.starts_with([' ', '\t', '\n', '\r', '\x0c']) {
        take(source, 1);
    }
    Some(
        char::from_u32(value)
            .filter(|c| *c != '\0')
            .unwrap_or(char::REPLACEMENT_CHARACTER),
    )
}

pub(super) fn raw<'a>(source: &mut &'a str) -> &'a str {
    let start = *source;
    // Escapes are rare. Take the plain run before looking for one.
    super::word(source);
    while next(source).is_some() {}
    &start[..start.len() - source.len()]
}

pub(in crate::css) fn matches(mut raw: &str, expected: &str) -> bool {
    // Retain borrowed source slices in the tokenizer. Compare decoded
    // characters only where a supported grammar needs the identifier.
    expected
        .chars()
        .all(|c| next(&mut raw).is_some_and(|v| v.eq_ignore_ascii_case(&c)))
        && raw.is_empty()
}

pub(in crate::css) fn decode(mut raw: &str) -> Option<String> {
    let mut decoded = String::new();
    while !raw.is_empty() {
        decoded.push(next(&mut raw)?);
    }
    Some(decoded)
}
