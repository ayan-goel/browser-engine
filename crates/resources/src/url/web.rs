//! Spelling that browsers repair before parsing (WHATWG URL, basic parser).
//! The strict parser still decides the scheme, host, port and address.
use super::{UrlError, check_length};
use std::fmt::Write;

pub(super) fn normalize(reference: &str) -> Result<String, UrlError> {
    check_length(reference)?;
    let trimmed = reference.trim_matches(|c: char| c <= ' ');
    let mut text = String::with_capacity(trimmed.len());
    let rest = match scheme(trimmed) {
        // Page references often name the insecure scheme and default port.
        Some((name, rest)) if name.eq_ignore_ascii_case("http") => {
            text.push_str("https:");
            let rest = slashes(rest);
            let end = rest[2.min(rest.len())..]
                .find(['/', '?', '#'])
                .map_or(rest.len(), |n| n + 2);
            let (authority, tail) = rest.split_at(end);
            text.push_str(authority.strip_suffix(":80").unwrap_or(authority));
            tail.to_owned()
        }
        Some((name, rest)) if name.eq_ignore_ascii_case("https") => {
            text.push_str("https:");
            slashes(rest)
        }
        _ => slashes(trimmed),
    };
    escape(&rest, &mut text)?;
    Ok(text)
}

fn scheme(text: &str) -> Option<(&str, &str)> {
    let (name, rest) = text.split_once(':')?;
    let valid = name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b));
    valid.then_some((name, rest))
}

/// A backslash separates path segments like a slash, up to the query.
fn slashes(text: &str) -> String {
    let end = text.find(['?', '#']).unwrap_or(text.len());
    text[..end].replace('\\', "/") + &text[end..]
}

/// Escape what the strict grammar refuses. An existing escape stays as it is
/// and a stray percent sign becomes one.
fn escape(text: &str, out: &mut String) -> Result<(), UrlError> {
    let bytes = text.as_bytes();
    let mut fragment = false;
    for (i, &b) in bytes.iter().enumerate() {
        let hex = |n: usize| bytes.get(i + n).is_some_and(u8::is_ascii_hexdigit);
        match b {
            b'\t' | b'\n' | b'\r' => {}
            b'%' if hex(1) && hex(2) => out.push('%'),
            b'#' if !fragment => {
                fragment = true;
                out.push('#');
            }
            _ if b.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/?".contains(&b) => {
                out.push(char::from(b));
            }
            _ => write!(out, "%{b:02X}").map_err(|_| UrlError::InvalidReference)?,
        }
    }
    check_length(out)
}

#[cfg(test)]
mod tests {
    use crate::{Url, UrlError};

    #[test]
    fn page_references_are_repaired_without_leaving_https() {
        let base = Url::parse("https://a.test/dir/page?x=1").unwrap();
        for (reference, expected) in [
            (" next.html\n", "https://a.test/dir/next.html"),
            ("a b|c.png", "https://a.test/dir/a%20b%7Cc.png"),
            ("caf\u{e9}?q=[1]", "https://a.test/dir/caf%C3%A9?q=%5B1%5D"),
            ("50%/x%2fy", "https://a.test/dir/50%25/x%2fy"),
            ("..\\up.css", "https://a.test/up.css"),
            ("http://b.test:80/x", "https://b.test/x"),
            ("HTTP://b.test?a=1", "https://b.test/?a=1"),
            ("//c.test/i.png", "https://c.test/i.png"),
            ("?page=2", "https://a.test/dir/page?page=2"),
            ("/w/load.php?a=b|c&d", "https://a.test/w/load.php?a=b%7Cc&d"),
            ("a#b#c", "https://a.test/dir/a#b%23c"),
        ] {
            let url = base.join_web(reference).unwrap();
            assert_eq!(url.as_str(), expected, "{reference}");
            assert_eq!(url.origin().scheme(), "https");
        }
    }

    #[test]
    fn repair_grants_no_other_scheme_host_or_credential() {
        let base = Url::parse("https://a.test/").unwrap();
        for reference in [
            "javascript:alert(1)",
            "data:text/html,x",
            "file:///etc/passwd",
            "ftp://b.test/",
            "http://user:secret@b.test/",
            "http://127.0.0.1/",
            "http://10.0.0.1:80/",
            "//localhost/",
            "http://printer/",
            "https://b.test%2f@c.test/",
        ] {
            assert!(base.join_web(reference).is_err(), "{reference}");
        }
        let long = "a".repeat(8193);
        assert_eq!(base.join_web(&long), Err(UrlError::TooLong));
        let grows = "\u{e9}".repeat(4000);
        assert_eq!(base.join_web(&grows), Err(UrlError::TooLong));
    }
}
