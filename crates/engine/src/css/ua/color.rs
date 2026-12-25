//! HTML's rules for parsing a legacy color value.
use super::super::{
    color::Color,
    token::Token::{Hash, Name},
};

// The Standard truncates to this length before it reads any digit, which
// also bounds the buffer that an attribute can request.
const MAX: usize = 128;

pub(super) fn legacy(text: &str) -> Option<u32> {
    if text.is_empty() {
        return None;
    }
    let text = text.trim_matches([' ', '\t', '\n', '\x0c', '\r']);
    if text.eq_ignore_ascii_case("transparent") {
        return None;
    }
    let short = text.strip_prefix('#').filter(|hex| hex.len() == 3);
    let known = match short {
        Some(hex) => Color::parse(&[Hash(hex)]),
        None => Color::parse(&[Name(text)]),
    };
    if let Some(Color::Rgba(value)) = known {
        return Some(value);
    }
    // The engine knows few of the CSS color names. Reading one of the others
    // as digits would paint an unrelated color, so ignore plain words.
    if text.bytes().all(|b| b.is_ascii_alphabetic()) && !text.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    let mut digits = Vec::with_capacity(MAX + 2);
    for c in text.chars().take(MAX) {
        // Characters outside the BMP count as two in the Standard.
        digits.extend(std::iter::repeat_n(c, c.len_utf16()));
    }
    digits.truncate(MAX);
    if digits.first() == Some(&'#') {
        digits.remove(0);
    }
    while digits.is_empty() || !digits.len().is_multiple_of(3) {
        digits.push('0');
    }
    let length = digits.len() / 3;
    let mut parts = [0, 1, 2].map(|i| &digits[i * length..(i + 1) * length]);
    if length > 8 {
        parts = parts.map(|part| &part[length - 8..]);
    }
    let value = |c: &char| c.to_digit(16).unwrap_or(0);
    while parts[0].len() > 2 && parts.iter().all(|part| value(&part[0]) == 0) {
        parts = parts.map(|part| &part[1..]);
    }
    let rgb = parts.iter().fold(0, |rgb, part| {
        rgb << 8 | part.iter().take(2).fold(0, |n, c| n << 4 | value(c))
    });
    Some(rgb << 8 | 255)
}
