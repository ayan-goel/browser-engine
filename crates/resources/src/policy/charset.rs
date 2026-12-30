//! Everything past the broker is UTF-8. Decode the declared encoding here so
//! no later parser can disagree about where a tag or a quote begins.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Encoding {
    Utf8,
    Utf16Le,
    Utf16Be,
    Latin,
}

/// Windows-1252 at 0x80. Every other byte is its own code point. The five
/// unassigned ones stay control characters, as the Encoding Standard says.
const HIGH: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

pub(super) fn decode(body: &[u8], label: Option<&str>, markup: bool) -> String {
    let (encoding, skip) = match body {
        // A mark at the start wins over every declaration.
        [0xef, 0xbb, 0xbf, ..] => (Encoding::Utf8, 3),
        [0xff, 0xfe, ..] => (Encoding::Utf16Le, 2),
        [0xfe, 0xff, ..] => (Encoding::Utf16Be, 2),
        _ => {
            let declared = label
                .and_then(named)
                .or_else(|| markup.then(|| in_markup(body)).flatten());
            (declared.unwrap_or_else(|| guess(body)), 0)
        }
    };
    let body = &body[skip..];
    match encoding {
        Encoding::Utf8 => String::from_utf8_lossy(body).into_owned(),
        Encoding::Latin => body
            .iter()
            .map(|&b| match b {
                0x80..=0x9f => HIGH[usize::from(b - 0x80)],
                b => char::from(b),
            })
            .collect(),
        Encoding::Utf16Le => wide(body, u16::from_le_bytes),
        Encoding::Utf16Be => wide(body, u16::from_be_bytes),
    }
}

fn wide(body: &[u8], unit: fn([u8; 2]) -> u16) -> String {
    let (pairs, rest) = body.as_chunks::<2>();
    let units = pairs.iter().map(|pair| unit(*pair));
    let mut text: String = char::decode_utf16(units)
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect();
    if !rest.is_empty() {
        text.push(char::REPLACEMENT_CHARACTER);
    }
    text
}

/// Labels without a table here fall through to the guess, so their ASCII
/// markup still reads correctly.
fn named(label: &str) -> Option<Encoding> {
    match label.trim_ascii().to_ascii_lowercase().as_str() {
        "utf-8" | "utf8" | "unicode-1-1-utf-8" => Some(Encoding::Utf8),
        "utf-16" | "utf-16le" => Some(Encoding::Utf16Le),
        "utf-16be" => Some(Encoding::Utf16Be),
        "iso-8859-1" | "iso8859-1" | "latin1" | "windows-1252" | "cp1252" | "us-ascii"
        | "ascii" => Some(Encoding::Latin),
        _ => None,
    }
}

/// Undeclared pages are UTF-8 today unless their bytes cannot be.
fn guess(body: &[u8]) -> Encoding {
    if std::str::from_utf8(body).is_ok() {
        Encoding::Utf8
    } else {
        Encoding::Latin
    }
}

/// The first `charset` inside a meta tag near the top of the file. A wide
/// encoding cannot be declared in bytes that are readable as ASCII.
fn in_markup(body: &[u8]) -> Option<Encoding> {
    let head = body[..body.len().min(4096)].to_ascii_lowercase();
    let mut rest = head.as_slice();
    while let Some(at) = find(rest, b"<meta") {
        rest = &rest[at + 5..];
        let end = find(rest, b">").unwrap_or(rest.len());
        let (tag, tail) = rest.split_at(end);
        rest = tail;
        let Some(at) = find(tag, b"charset") else {
            continue;
        };
        let value = tag[at + 7..].trim_ascii_start();
        let Some(value) = value.strip_prefix(b"=") else {
            continue;
        };
        let value = value.trim_ascii_start();
        let value = value.strip_prefix(b"\"").unwrap_or(value);
        let value = value.strip_prefix(b"'").unwrap_or(value);
        let end = value
            .iter()
            .position(|b| b"\"'; />".contains(b) || b.is_ascii_whitespace())
            .unwrap_or(value.len());
        return match named(std::str::from_utf8(&value[..end]).ok()?)? {
            Encoding::Utf16Le | Encoding::Utf16Be => Some(Encoding::Utf8),
            encoding => Some(encoding),
        };
    }
    None
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::decode;

    #[test]
    fn marks_then_headers_then_markup_then_bytes_choose_the_encoding() {
        let page = |tag: &str, tail: &[u8]| [tag.as_bytes(), tail].concat();
        let latin = page("<meta charset=ISO-8859-1>", b"caf\xe9 \x93q\x94");
        assert!(decode(&latin, None, true).ends_with("café “q”"));
        let old = "<META http-equiv=Content-Type content='text/html; charset=windows-1252'>";
        assert!(decode(&page(old, b"\x80"), None, true).ends_with('€'));
        // The header overrides the page, and a mark overrides both.
        assert!(decode(&latin, Some("UTF-8"), true).contains('\u{fffd}'));
        let marked = [b"\xef\xbb\xbf".as_slice(), "é".as_bytes()].concat();
        assert_eq!(decode(&marked, Some("iso-8859-1"), true), "é");
        assert_eq!(decode(b"\xff\xfeh\0i\0", Some("utf-8"), true), "hi");
        assert_eq!(decode(b"\0h\0i!", Some("utf-16be"), false), "hi\u{fffd}");
        // Nothing declared, or only an encoding without a table.
        assert_eq!(decode("é".as_bytes(), None, true), "é");
        assert_eq!(decode(b"\xe9", Some("koi8-r"), false), "é");
        assert_eq!(
            decode("<meta charset=utf-16>é".as_bytes(), None, true)
                .chars()
                .last(),
            Some('é')
        );
    }
}
