//! Source lists. Text outside the grammar matches nothing, so a mistake in
//! a policy blocks a load and never permits one.
use crate::{Origin, Url, dns};

pub(super) fn matches(list: &[String], url: &Url, document: &Origin, redirected: bool) -> bool {
    // 'none' needs no case of its own. It is no source, so it matches
    // nothing alone and changes nothing beside other sources.
    list.iter()
        .any(|expression| source(expression, url, document, redirected))
}

fn source(expression: &str, url: &Url, document: &Origin, redirected: bool) -> bool {
    let origin = url.origin();
    if expression == "*" {
        return matches!(origin.scheme(), "http" | "https") || origin.scheme() == document.scheme();
    }
    if expression.eq_ignore_ascii_case("'self'") {
        return origin == document;
    }
    if let Some(name) = expression.strip_suffix(':').filter(|name| scheme(name)) {
        return covers(name, origin.scheme());
    }
    let (required, rest) = match expression.split_once("://") {
        Some((name, rest)) if scheme(name) => (name, rest),
        Some(_) => return false,
        None => (document.scheme(), expression),
    };
    let (authority, path) = match rest.find('/') {
        Some(index) => rest.split_at(index),
        None => (rest, ""),
    };
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    covers(required, origin.scheme())
        && host_covers(host, origin.host())
        && port_covers(port, origin)
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/-._~".contains(&b))
        && (redirected || path_covers(path, url))
}

fn scheme(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
}

/// An insecure expression also covers the secure scheme.
fn covers(expression: &str, scheme: &str) -> bool {
    expression.eq_ignore_ascii_case(scheme)
        || (expression.eq_ignore_ascii_case("http") && scheme == "https")
}

fn host_covers(pattern: &str, host: &str) -> bool {
    if dns::is_literal(host) {
        return false;
    }
    if pattern == "*" {
        return true;
    }
    let labels = |name: &str| {
        name.split('.').all(|label| {
            !label.is_empty()
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    };
    let host = host.to_ascii_lowercase();
    match pattern.strip_prefix("*.") {
        // The dot stays in the comparison. `*.a.test` covers neither
        // `a.test` itself nor `evila.test`.
        Some(parent) => {
            labels(parent) && host.ends_with(&format!(".{}", parent.to_ascii_lowercase()))
        }
        None => labels(pattern) && pattern.eq_ignore_ascii_case(&host),
    }
}

fn port_covers(port: Option<&str>, origin: &Origin) -> bool {
    let default = match origin.scheme() {
        "https" => 443,
        "http" => 80,
        _ => return false,
    };
    match port {
        None => origin.port() == Some(default),
        Some("*") => true,
        Some(digits) => {
            digits.bytes().all(|b| b.is_ascii_digit())
                && digits
                    .parse::<u16>()
                    .is_ok_and(|n| origin.port() == Some(n))
        }
    }
}

fn path_covers(expected: &str, url: &Url) -> bool {
    if expected.is_empty() {
        return true;
    }
    let target = url.request_target();
    let actual = target.split_once('?').map_or(target, |(path, _)| path);
    let actual: Vec<_> = actual.split('/').collect();
    let mut wanted: Vec<_> = expected.split('/').collect();
    // A trailing slash names a directory. Anything else is one exact file.
    let directory = expected.ends_with('/');
    if wanted.len() > actual.len() || (!directory && wanted.len() != actual.len()) {
        return false;
    }
    if directory {
        wanted.pop();
    }
    wanted
        .iter()
        .zip(&actual)
        .all(|(a, b)| decode(a) == decode(b))
}

fn decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let digit = |index: usize| {
        let byte = *bytes.get(index)?;
        char::from(byte).to_digit(16).map(|n| n as u8)
    };
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match (bytes[index], digit(index + 1), digit(index + 2)) {
            (b'%', Some(high), Some(low)) => {
                output.push(high * 16 + low);
                index += 3;
            }
            (byte, ..) => {
                output.push(byte);
                index += 1;
            }
        }
    }
    output
}

/// Never grant nonce or hash exceptions without proving the element is
/// nonceable or hashing its exact source. Even a malformed strict token
/// suppresses the compatibility fallback in this implementation.
pub(super) fn all_inline(list: &[String]) -> bool {
    let mut allow = false;
    for expression in list {
        let token = expression.to_ascii_lowercase();
        if token.starts_with("'nonce-") || token.starts_with("'sha") {
            return false;
        }
        allow |= token == "'unsafe-inline'";
    }
    allow
}

/// Whether the list gives up its hosts and keywords for nonces and hashes.
pub(super) fn strict(list: &[String]) -> bool {
    list.iter()
        .any(|word| word.eq_ignore_ascii_case("'strict-dynamic'"))
}
