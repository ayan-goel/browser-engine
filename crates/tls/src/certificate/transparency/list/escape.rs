//! The escapes of RFC 8259 section 7, after the backslash.

pub(super) fn read(rest: &mut &str) -> Option<char> {
    let mut chars = rest.chars();
    let kind = chars.next()?;
    *rest = chars.as_str();
    Some(match kind {
        '"' | '\\' | '/' => kind,
        'b' => '\x08',
        'f' => '\x0c',
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'u' => return unicode(rest),
        _ => return None,
    })
}

fn unicode(rest: &mut &str) -> Option<char> {
    let first = unit(rest)?;
    if !(0xd800..0xdc00).contains(&first) {
        // A lone low surrogate is not a character and is refused here.
        return char::from_u32(first);
    }
    *rest = rest.strip_prefix("\\u")?;
    let second = unit(rest)?;
    if !(0xdc00..0xe000).contains(&second) {
        return None;
    }
    char::from_u32(0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00))
}

fn unit(rest: &mut &str) -> Option<u32> {
    let (digits, tail) = rest.split_at_checked(4)?;
    // from_str_radix would also accept a sign.
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    *rest = tail;
    u32::from_str_radix(digits, 16).ok()
}
