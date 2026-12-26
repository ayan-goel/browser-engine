//! Text of one marker, from the predefined styles of CSS Counter Styles 3.
use crate::css::ListStyleType::{self, *};

/// Bijective base 26, so 27 is `aa`. The style has no zero or negative.
fn alphabetic(ordinal: i64, first: u8) -> Option<String> {
    let mut rest = u64::try_from(ordinal).ok().filter(|n| *n > 0)?;
    let mut letters = Vec::new();
    while rest > 0 {
        rest -= 1;
        letters.push(char::from(first + (rest % 26) as u8));
        rest /= 26;
    }
    Some(letters.into_iter().rev().collect())
}

/// The styles stop at 3999, which also bounds the length.
fn roman(ordinal: i64) -> Option<String> {
    const STEPS: [(i64, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut rest = Some(ordinal).filter(|n| (1..=3999).contains(n))?;
    let mut text = String::new();
    for (value, letters) in STEPS {
        while rest >= value {
            text.push_str(letters);
            rest -= value;
        }
    }
    Some(text)
}

/// `suffix` follows the whole label. Numbers outside a style's range use
/// decimal, as the Standard's fallback does.
pub(super) fn text(kind: ListStyleType, ordinal: i64, suffix: &str) -> Option<String> {
    let number = match kind {
        None => return Option::None,
        Disc => return Some(format!("•{suffix}")),
        Circle => return Some(format!("◦{suffix}")),
        Square => return Some(format!("▪{suffix}")),
        DisclosureOpen => return Some(format!("▼{suffix}")),
        DisclosureClosed => return Some(format!("►{suffix}")),
        Decimal => Option::None,
        LowerAlpha => alphabetic(ordinal, b'a'),
        UpperAlpha => alphabetic(ordinal, b'A'),
        LowerRoman => roman(ordinal),
        UpperRoman => roman(ordinal).map(|text| text.to_ascii_uppercase()),
    };
    let number = number.unwrap_or_else(|| ordinal.to_string());
    Some(format!("{number}.{suffix}"))
}

/// Browsers draw the triangle of a collapsible section themselves, in a
/// box that depends only on the font size. These two are in our faces.
pub(super) fn width(text: &str, size: f64) -> Option<f64> {
    text.starts_with(['▼', '►']).then_some(size * 1.06)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alphabets_and_numerals_follow_their_ranges() {
        for (kind, ordinal, expected) in [
            (LowerAlpha, 1, "a."),
            (LowerAlpha, 26, "z."),
            (LowerAlpha, 27, "aa."),
            (UpperAlpha, 702, "ZZ."),
            (UpperAlpha, 703, "AAA."),
            (LowerAlpha, 0, "0."),
            (LowerAlpha, -3, "-3."),
            (LowerRoman, 4, "iv."),
            (LowerRoman, 1994, "mcmxciv."),
            (UpperRoman, 3999, "MMMCMXCIX."),
            (UpperRoman, 4000, "4000."),
            (LowerRoman, 0, "0."),
            (Decimal, -1, "-1."),
            (Circle, 9, "◦"),
            (Square, 9, "▪"),
        ] {
            assert_eq!(text(kind, ordinal, "").as_deref(), Some(expected));
        }
        assert_eq!(text(None, 1, ""), Option::None);
        // The largest number any document can reach stays short.
        assert_eq!(text(LowerAlpha, 1 << 32, "").unwrap().len(), 8);
        assert_eq!(text(UpperAlpha, i64::MAX, "").unwrap().len(), 15);
    }
}
