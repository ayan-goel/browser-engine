//! Addresses as scripts see them. They may name any host, since a script can
//! build and compare them freely. Loading one is a separate decision.
const USUAL: [(&str, &str); 4] = [
    ("http", "80"),
    ("https", "443"),
    ("ws", "80"),
    ("wss", "443"),
];

/// Resolve like the URL Standard, for the forms that pages use.
pub fn resolve(base: &str, reference: &str) -> Option<String> {
    let reference: String = reference
        .trim_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    if let Some((scheme, rest)) = scheme(&reference) {
        let scheme = scheme.to_ascii_lowercase();
        if !special(&scheme) {
            return Some(format!("{scheme}:{}", encode(rest)));
        }
        let slashes = rest.trim_start_matches(['/', '\\']);
        return absolute(&scheme, slashes);
    }
    let (scheme, rest) = scheme(base)?;
    if !special(scheme) {
        return reference
            .starts_with('#')
            .then(|| format!("{base}{reference}"));
    }
    let base = absolute(scheme, rest.trim_start_matches('/'))?;
    let start = base.find("://")? + 3;
    let root = base[start..].find('/')? + start;
    if let Some(rest) = reference.strip_prefix("//") {
        return absolute(scheme, rest);
    }
    let cut = |text: &str, marks: &[char]| text.find(marks).unwrap_or(text.len());
    let without = |marks: &[char]| &base[..root + cut(&base[root..], marks)];
    Some(match reference.chars().next() {
        None => without(&['#']).to_owned(),
        Some('#') => format!("{}{}", without(&['#']), encode(&reference)),
        Some('?') => format!("{}{}", without(&['?', '#']), encode(&reference)),
        Some('/' | '\\') => format!("{}{}", &base[..root], path(&reference)),
        Some(_) => {
            let folder = without(&['?', '#']);
            let folder = &folder[root..folder.rfind('/')? + 1];
            format!("{}{}", &base[..root], path(&format!("{folder}{reference}")))
        }
    })
}

fn scheme(text: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = text.split_once(':')?;
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.');
    (scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.chars().all(word))
        .then_some((scheme, rest))
}

fn special(scheme: &str) -> bool {
    USUAL
        .iter()
        .any(|(name, _)| scheme.eq_ignore_ascii_case(name))
}

fn absolute(scheme: &str, rest: &str) -> Option<String> {
    let scheme = scheme.to_ascii_lowercase();
    let end = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let (user, host) = authority
        .rsplit_once('@')
        .map_or(("", authority), |(u, h)| (u, h));
    let (name, port) = match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => (name, port),
        Some(_) if !host.starts_with('[') => return None,
        _ => (host, ""),
    };
    if name.is_empty() || name.contains([' ', '<', '>', '^', '|', '%']) {
        return None;
    }
    let usual = port.is_empty() || USUAL.contains(&(scheme.as_str(), port));
    let mut out = format!("{scheme}://");
    if !user.is_empty() {
        out += user;
        out.push('@');
    }
    out += &name.to_lowercase();
    if !usual {
        out.push(':');
        out += port;
    }
    out += &if tail.starts_with(['/', '\\']) {
        path(tail)
    } else {
        format!("/{}", encode(tail))
    };
    Some(out)
}

/// Remove dot segments before the query and escape what has to be escaped.
fn path(text: &str) -> String {
    let (path, suffix) = text.split_at(text.find(['?', '#']).unwrap_or(text.len()));
    let path = path.replace('\\', "/");
    let mut parts: Vec<&str> = vec![];
    let mut pieces = path.split('/').skip(1).peekable();
    while let Some(part) = pieces.next() {
        let last = pieces.peek().is_none();
        match part {
            "." | ".." => {
                if part == ".." {
                    parts.pop();
                }
                if last {
                    parts.push("");
                }
            }
            part => parts.push(part),
        }
    }
    format!("/{}{}", encode(&parts.join("/")), encode(suffix))
}

fn encode(text: &str) -> String {
    let plain = |b: u8| (b'!'..=b'~').contains(&b) && !matches!(b, b'"' | b'<' | b'>' | b'`');
    if text.bytes().all(plain) {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len() + 16);
    for byte in text.bytes() {
        if plain(byte) {
            out.push(byte.into());
        } else {
            out += &format!("%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
#[test]
fn references_resolve_as_in_a_browser() {
    let base = "https://Example.com:443/a/b/c?q=1#f";
    for (reference, expected) in [
        ("", "https://example.com/a/b/c?q=1"),
        ("#x", "https://example.com/a/b/c?q=1#x"),
        ("?r", "https://example.com/a/b/c?r"),
        ("d", "https://example.com/a/b/d"),
        ("../d/./e/..", "https://example.com/a/d/"),
        ("/x/../y z?é", "https://example.com/y%20z?%C3%A9"),
        ("//h:8080", "https://h:8080/"),
        ("HTTP://n", "http://n/"),
        ("mailto:a@b", "mailto:a@b"),
        ("data:,x y", "data:,x%20y"),
    ] {
        assert_eq!(
            resolve(base, reference).as_deref(),
            Some(expected),
            "{reference}"
        );
    }
    assert_eq!(resolve("http://n", "/p").as_deref(), Some("http://n/p"));
    assert_eq!(resolve("", "/p"), None);
    assert_eq!(resolve("", "https://"), None);
}
