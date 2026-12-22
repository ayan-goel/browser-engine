//! A page title is an untrusted label for the shell, never markup.
use crate::Error;

pub(super) const MAX_BYTES: usize = 512;

// Controls could split a label across lines. Bidirectional formatting could
// reorder the browser's own text beside it, such as an address or a warning.
fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}')
}

/// Collapse whitespace, drop unsafe characters and cut at a whole scalar.
pub(crate) fn clean(parts: impl Iterator<Item = char>) -> String {
    let mut title = String::new();
    let mut gap = false;
    for c in parts {
        if c.is_whitespace() {
            gap = !title.is_empty();
            continue;
        }
        if hidden(c) {
            continue;
        }
        if title.len() + usize::from(gap) + c.len_utf8() > MAX_BYTES {
            break;
        }
        if std::mem::take(&mut gap) {
            title.push(' ');
        }
        title.push(c);
    }
    title
}

pub(super) fn check(title: &str) -> Result<(), Error> {
    if title.len() > MAX_BYTES {
        return Err(Error::Limit);
    }
    // The renderer already cleans its title. A reply that skipped that step
    // came from a compromised guest, so refuse the frame with it.
    if title.chars().any(hidden) {
        return Err(Error::Malformed);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_collapse_space_and_cannot_hide_or_reorder_text() {
        let clean = |s: &str| clean(s.chars());
        assert_eq!(
            clean("\n  The\tcolor \u{a0} of  a pixel\n"),
            "The color of a pixel"
        );
        assert_eq!(clean("safe\u{202e}\u{0}\u{7f}.txt\u{2066}"), "safe.txt");
        assert_eq!(clean(" \n "), "");
        let long = clean(&"é ".repeat(400));
        assert!(long.len() <= MAX_BYTES && long.ends_with('é'));
        check(&long).unwrap();
        for bad in ["a\nb", "a\u{202e}b", "a\u{85}b"] {
            assert_eq!(check(bad), Err(Error::Malformed));
        }
        assert_eq!(check(&"x".repeat(513)), Err(Error::Limit));
    }
}
