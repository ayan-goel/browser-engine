//! Values that only pages in quirks mode may write. The Standard admits
//! them in the listed properties and nowhere else.
use super::token::Token::{self, *};

fn takes_length(name: &str) -> bool {
    matches!(
        name,
        "border-spacing"
            | "border-width"
            | "font-size"
            | "height"
            | "letter-spacing"
            | "margin"
            | "max-height"
            | "max-width"
            | "min-height"
            | "min-width"
            | "padding"
            | "text-indent"
            | "top"
            | "width"
            | "word-spacing"
            | "border-top-width"
            | "border-right-width"
            | "border-bottom-width"
            | "border-left-width"
            | "margin-top"
            | "margin-right"
            | "margin-bottom"
            | "margin-left"
            | "padding-top"
            | "padding-right"
            | "padding-bottom"
            | "padding-left"
    )
}

fn takes_color(name: &str) -> bool {
    matches!(
        name,
        "color"
            | "background-color"
            | "border-color"
            | "border-top-color"
            | "border-right-color"
            | "border-bottom-color"
            | "border-left-color"
    )
}

/// Digits that a missing `#` turned into another token. A number has lost
/// its leading zeros, which are restored up to six places.
fn hex(token: &Token<'_>) -> Option<String> {
    let text = match *token {
        Name(text) => text.to_owned(),
        Number(n, unit) if n >= 0. && n.fract() == 0. && n < 1e9 => format!("{n}{unit}"),
        _ => return None,
    };
    let text = if matches!(token, Number(..)) {
        format!("{text:0>6}")
    } else {
        text
    };
    (matches!(text.len(), 3 | 6) && text.bytes().all(|b| b.is_ascii_hexdigit())).then_some(text)
}

/// Call `read` with the value in ordinary syntax if a quirk applies. The
/// caller has already failed to read it as it stands.
pub(super) fn rewrite<T>(
    name: &str,
    values: &[Token<'_>],
    read: impl FnOnce(&[Token<'_>]) -> Option<T>,
) -> Option<T> {
    if takes_length(name) {
        let fixed: Vec<_> = values
            .iter()
            .map(|token| match *token {
                Number(n, "") => Number(n, "px"),
                token => token,
            })
            .collect();
        return read(&fixed);
    }
    if takes_color(name) {
        let digits: Vec<_> = values.iter().map(hex).collect();
        let fixed: Vec<_> = values
            .iter()
            .zip(&digits)
            .map(|(token, digits)| digits.as_deref().map_or(*token, Hash))
            .collect();
        return read(&fixed);
    }
    None
}
