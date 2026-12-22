use std::fmt::Write;

pub(super) fn pair(data: &mut String, name: &str, value: &str) -> Option<()> {
    if !data.is_empty() {
        data.push('&');
    }
    component(data, name)?;
    data.push('=');
    component(data, value)
}

fn component(data: &mut String, text: &str) -> Option<()> {
    // Bound expansion before appending each escaped byte. The caller drops
    // partial output on failure and checks GET against the full URL budget.
    if data.len() > 8192 {
        return None;
    }
    for byte in text.bytes() {
        let plain = byte.is_ascii_alphanumeric() || b"*-._ ".contains(&byte);
        if data.len() + if plain { 1 } else { 3 } > 8192 {
            return None;
        }
        match byte {
            b' ' => data.push('+'),
            _ if plain => data.push(char::from(byte)),
            _ => write!(data, "%{byte:02X}").ok()?,
        }
    }
    Some(())
}
