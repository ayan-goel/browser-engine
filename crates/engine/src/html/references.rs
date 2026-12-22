pub(super) fn expand(mut text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    while let Some((before, after)) = text.split_once('&') {
        output.push_str(before);
        // Stop at the next ampersand too. Otherwise a run of malformed
        // references repeatedly scans to the same final semicolon.
        if let Some(end) = after.find(['&', ';']) {
            if after.as_bytes()[end] == b';' {
                if let Some(value) = entity(&after[..end]) {
                    output.push(value);
                    text = &after[end + 1..];
                    continue;
                }
            }
        }
        output.push('&');
        text = after;
    }
    output.push_str(text);
    output
}

fn entity(name: &str) -> Option<char> {
    Some(match name {
        "lt" | "LT" => '<',
        "gt" | "GT" => '>',
        "amp" | "AMP" => '&',
        "quot" | "QUOT" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        "copy" => '©',
        "mdash" => '—',
        "ndash" => '–',
        _ => {
            let number = name.strip_prefix('#')?;
            let (digits, radix) = match number.strip_prefix(['x', 'X']) {
                Some(hex) => (hex, 16),
                None => (number, 10),
            };
            if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
                return None;
            }
            u32::from_str_radix(digits, radix)
                .ok()
                .and_then(char::from_u32)
                .filter(|&c| c != '\0')
                .unwrap_or('�')
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entities_are_expanded_once() {
        assert_eq!(
            expand("&amp;lt;&lt;&#x1f30d;&#50;&bad;&#0;&nbsp;"),
            "&lt;<🌍2&bad;�\u{a0}"
        );
    }
}
