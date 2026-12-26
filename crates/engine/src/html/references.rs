//! Character references, as the HTML Standard decodes them.

/// Every named reference of the Standard in byte order, one to a line. A
/// comma marks an old name that also works without its semicolon.
const NAMES: &str = include_str!("references/names.txt");

// INVARIANT: bounds of the table above. They limit the search at each
// ampersand, so hostile text costs no more than its length.
const LONGEST: usize = 31;
const LONGEST_OLD: usize = 6;

/// What Windows-1252 shows for the bytes 0x80 to 0x9F. Old pages wrote
/// these numbers for quotes and dashes, and the Standard keeps them.
const WINDOWS: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Text,
    /// Old links hold parameters such as `&copy=1`, which stay as written.
    Attribute,
}

pub(super) fn expand(mut text: &str, place: Place) -> String {
    let mut output = String::with_capacity(text.len());
    while let Some((before, after)) = text.split_once('&') {
        output.push_str(before);
        text = after;
        let found = match after.strip_prefix('#') {
            Some(number) => numeric(number, &mut output),
            None => named(after, place, &mut output),
        };
        match found {
            Some(rest) => text = rest,
            None => output.push('&'),
        }
    }
    output.push_str(text);
    output
}

/// Append the character and return the text behind the reference.
fn numeric<'a>(text: &'a str, output: &mut String) -> Option<&'a str> {
    let (text, radix) = match text.strip_prefix(['x', 'X']) {
        Some(hex) => (hex, 16),
        None => (text, 10),
    };
    let end = text
        .find(|c: char| !c.is_digit(radix))
        .unwrap_or(text.len());
    if end == 0 {
        return None;
    }
    let code = text[..end].chars().try_fold(0_u32, |code, digit| {
        code.checked_mul(radix)?.checked_add(digit.to_digit(radix)?)
    });
    let shown = match code {
        Some(code @ 0x80..=0x9f) => WINDOWS[code as usize - 0x80],
        Some(0) | None => '\u{fffd}',
        Some(code) => char::from_u32(code).unwrap_or('\u{fffd}'),
    };
    output.push(shown);
    let rest = &text[end..];
    Some(rest.strip_prefix(';').unwrap_or(rest))
}

fn named<'a>(text: &'a str, place: Place, output: &mut String) -> Option<&'a str> {
    let run = text.bytes().take(LONGEST + 1);
    let end = run.take_while(u8::is_ascii_alphanumeric).count();
    if let Some(rest) = text[end..].strip_prefix(';')
        && let Some((value, _)) = find(&text[..end])
    {
        output.push_str(value);
        return Some(rest);
    }
    let (value, length) = (2..=end.min(LONGEST_OLD)).rev().find_map(|length| {
        let (value, old) = find(&text[..length])?;
        old.then_some((value, length))
    })?;
    let rest = &text[length..];
    let next = rest.bytes().next();
    if place == Place::Attribute && next.is_some_and(|b| b == b'=' || b.is_ascii_alphanumeric()) {
        return None;
    }
    output.push_str(value);
    Some(rest)
}

/// Halve the table by its bytes and then settle on a whole line.
fn find(name: &str) -> Option<(&'static str, bool)> {
    // The one value that would end its own line.
    if name == "NewLine" {
        return Some(("\n", false));
    }
    let bytes = NAMES.as_bytes();
    let (mut low, mut high) = (0, bytes.len());
    while low < high {
        let middle = low + (high - low) / 2;
        let before = bytes[low..middle].iter().rposition(|&b| b == b'\n');
        let start = before.map_or(low, |at| low + at + 1);
        let length = bytes[start..].iter().position(|&b| b == b'\n')?;
        let line = &NAMES[start..start + length];
        let mark = line.bytes().position(|b| matches!(b, b';' | b','))?;
        match line[..mark].cmp(name) {
            std::cmp::Ordering::Equal => {
                return Some((&line[mark + 1..], line.as_bytes()[mark] == b','));
            }
            std::cmp::Ordering::Less => low = start + length + 1,
            std::cmp::Ordering::Greater => high = start,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{Place::*, *};

    #[test]
    fn references_are_expanded_once() {
        for (text, expected) in [
            (
                "&amp;lt;&lt;&#x1f30d;&#50;&bad;&#0;&nbsp;",
                "&lt;<🌍2&bad;�\u{a0}",
            ),
            ("&rsquo;&eacute;&rarr;&hellip;&shy;", "’é→…\u{ad}"),
            ("&#146;&#x97;&#151;&#8217", "’——’"),
            (
                "&copy 2026 &copyright; &notit; &amp",
                "© 2026 ©right; ¬it; &",
            ),
            ("&notin; &NotEqualTilde;&fjlig;", "∉ ≂\u{338}fj"),
            ("&NewLine;&Tab;|", "\n\t|"),
            ("&#xd800;&#x110000;&#99999999999999;", "���"),
            ("& &; &# &#x; &#xg; &1; &é;", "& &; &# &#x; &#xg; &1; &é;"),
            ("&&amp;&&lt", "&&&<"),
        ] {
            assert_eq!(expand(text, Text), expected, "{text}");
        }
    }

    #[test]
    fn old_names_in_an_attribute_keep_link_parameters() {
        for (text, expected) in [
            ("a?b=1&copy=2&lang=3", "a?b=1&copy=2&lang=3"),
            ("a?b&notify&not;&copy;", "a?b&notify¬©"),
            ("x&amp y&lt", "x& y<"),
            ("&#38=1", "&=1"),
        ] {
            assert_eq!(expand(text, Attribute), expected, "{text}");
        }
    }

    #[test]
    fn every_name_is_found_and_the_table_keeps_its_order() {
        let lines: Vec<_> = NAMES.lines().collect();
        assert_eq!(lines.len(), 2124);
        let split = |line: &'static str| {
            let mark = line.find([';', ',']).unwrap();
            (&line[..mark], &line[mark + 1..], &line[mark..=mark] == ",")
        };
        assert!(lines.is_sorted_by_key(|line| split(line).0));
        let mut old = 0;
        for (name, value, bare) in lines.into_iter().map(split) {
            assert_eq!(find(name), Some((value, bare)), "{name}");
            assert!(name.len() <= LONGEST && (!bare || name.len() <= LONGEST_OLD));
            old += usize::from(bare);
        }
        assert_eq!(old, 106);
        for name in ["", "a", "zzzz", "AElig0", "amp;"] {
            assert_eq!(find(name), None);
        }
    }

    #[test]
    fn a_run_of_ampersands_stays_linear() {
        let text = "&aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".repeat(20_000);
        assert_eq!(expand(&text, Text), text);
    }
}
