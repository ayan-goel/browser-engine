//! Pictures written into the page itself as `data:` addresses.

/// The bytes of one address, or nothing if it is not one of these.
pub fn inline(address: &str) -> Option<Vec<u8>> {
    let address = address.trim_ascii();
    let scheme = address.get(..5)?;
    if !scheme.eq_ignore_ascii_case("data:") || address.len() > super::MAX_ENCODED {
        return None;
    }
    let (kind, body) = address[5..].split_once(',')?;
    let bytes = percent(body);
    if !kind.trim_ascii().to_ascii_lowercase().ends_with(";base64") {
        return Some(bytes);
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let (mut bits, mut count) = (0_u32, 0);
    for byte in bytes {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            _ if byte.is_ascii_whitespace() => continue,
            _ => return None,
        };
        bits = bits << 6 | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    Some(out)
}

fn percent(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = |i: usize| char::from(*bytes.get(i)?).to_digit(16);
        if bytes[at] == b'%'
            && let (Some(high), Some(low)) = (hex(at + 1), hex(at + 2))
        {
            out.push((high * 16 + low) as u8);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    out
}

#[cfg(test)]
#[test]
fn both_spellings_give_the_same_bytes_and_other_schemes_give_none() {
    for text in [
        "data:text/plain,a%20b",
        "data:,a b",
        "DATA:x;base64,YSBi",
        "data:x;charset=utf-8;base64,YSBi%3D%3D",
        " data:x;base64,YS Bi\n",
    ] {
        assert_eq!(inline(text).as_deref(), Some(&b"a b"[..]), "{text}");
    }
    for text in [
        "",
        "data:",
        "data:x",
        "https://a.test/,a",
        "data:;base64,*",
        "d\u{e9}ta:,a",
    ] {
        assert_eq!(inline(text), None, "{text}");
    }
}
