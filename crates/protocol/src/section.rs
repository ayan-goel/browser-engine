//! Opening and closing `details` sections. The renderer only says which one
//! a person pressed. The session changes its own copy of the page.

const PREFIX: &str = "\u{1f}open:";

pub(crate) fn section(place: usize) -> String {
    format!("{PREFIX}{place}")
}

/// The place among all sections of the page that this hit names.
pub fn section_target(target: &str) -> Option<usize> {
    let digits = target.strip_prefix(PREFIX)?;
    (digits.len() <= 6 && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digits.parse().ok())?
}

/// Open the section at this place, or close it if it is open. False means
/// the markup has no such section or no room for the change.
pub fn toggle_section(html: &mut Vec<u8>, place: usize) -> bool {
    let Some(at) = starts(html).nth(place) else {
        return false;
    };
    let from = at + b"<details".len();
    match attribute(&html[from..]) {
        Some(found) => {
            html.drain(from + found.start..from + found.end);
        }
        None if html.len() + 5 <= crate::PageRequest::MAX_HTML => {
            html.splice(from..from, *b" open");
        }
        None => return false,
    }
    true
}

/// Offsets of the tags that start a section, outside comments and raw text.
fn starts(html: &[u8]) -> impl Iterator<Item = usize> {
    let mut at = 0;
    std::iter::from_fn(move || {
        loop {
            at += html.get(at..)?.iter().position(|b| *b == b'<')?;
            let rest = &html[at..];
            if rest.starts_with(b"<!--") {
                at += 4 + find(&rest[4..], b"-->").unwrap_or(rest.len());
                continue;
            }
            let raw = ["script", "style", "textarea", "title", "xmp"];
            if let Some(name) = raw.iter().find(|name| named(rest, name)) {
                let end = format!("</{name}");
                at += 1 + find(&rest[1..], end.as_bytes()).unwrap_or(rest.len());
                continue;
            }
            at += 1;
            if named(rest, "details") {
                return Some(at - 1);
            }
        }
    })
}

fn named(tag: &[u8], name: &str) -> bool {
    let end = name.len() + 1;
    tag.get(1..end)
        .is_some_and(|text| text.eq_ignore_ascii_case(name.as_bytes()))
        && tag
            .get(end)
            .is_none_or(|b| b.is_ascii_whitespace() || matches!(b, b'>' | b'/'))
}

fn find(text: &[u8], wanted: &[u8]) -> Option<usize> {
    text.windows(wanted.len())
        .position(|part| part.eq_ignore_ascii_case(wanted))
}

/// Where the `open` attribute of a tag lies, with the space before it.
fn attribute(tag: &[u8]) -> Option<std::ops::Range<usize>> {
    let mut at = 0;
    let space = |b: u8| b.is_ascii_whitespace() || b == b'/';
    loop {
        let start = at;
        while space(*tag.get(at)?) {
            at += 1;
        }
        if tag[at] == b'>' {
            return None;
        }
        let name = at;
        while !space(*tag.get(at)?) && !matches!(tag[at], b'>' | b'=') {
            at += 1;
        }
        let found = tag[name..at].eq_ignore_ascii_case(b"open");
        if tag[at] == b'=' {
            at += 1;
            match *tag.get(at)? {
                quote @ (b'"' | b'\'') => {
                    at += 2 + tag[at + 1..].iter().position(|b| *b == quote)?;
                }
                _ => {
                    while !space(*tag.get(at)?) && tag[at] != b'>' {
                        at += 1;
                    }
                }
            }
        }
        if found {
            return Some(start..at);
        }
        // A stray sign would otherwise never move on.
        at = at.max(name + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_opens_and_closes_where_the_markup_has_it() {
        let html = "<!-- <details> --><script>'<details>'</script><DETAILS class='a>b' id=x>1\
            <details\nopen=\"\" id=y>2</details></details><detailsx><details/>";
        let mut page = html.as_bytes().to_vec();
        assert!(toggle_section(&mut page, 0));
        assert!(toggle_section(&mut page, 1));
        assert!(toggle_section(&mut page, 2));
        assert!(!toggle_section(&mut page, 3));
        let text = String::from_utf8(page.clone()).unwrap();
        assert!(text.contains("<DETAILS open class='a>b' id=x>"), "{text}");
        assert!(text.contains("<details id=y>"), "{text}");
        assert!(text.ends_with("<details open/>"), "{text}");
        for place in 0..3 {
            assert!(toggle_section(&mut page, place));
        }
        let back = String::from_utf8(page).unwrap();
        assert_eq!(back.replace(" open", ""), html.replace("\nopen=\"\"", ""));
    }

    #[test]
    fn broken_markup_and_a_full_page_are_left_alone() {
        for html in [
            "",
            "<details",
            "<details open",
            "<details a=\"",
            "<!--<details>",
            "<",
        ] {
            let mut page = html.as_bytes().to_vec();
            toggle_section(&mut page, 0);
            assert!(page.len() <= html.len() + 5);
        }
        let mut page = b"<details>".to_vec();
        page.resize(crate::PageRequest::MAX_HTML, b' ');
        assert!(!toggle_section(&mut page, 0));
        assert_eq!(section_target(&section(12)), Some(12));
        for bad in [
            "open:1",
            "\u{1f}open:",
            "\u{1f}open:-1",
            "\u{1f}open:1234567",
        ] {
            assert_eq!(section_target(bad), None);
        }
    }
}
