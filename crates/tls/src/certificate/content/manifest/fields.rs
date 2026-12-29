use super::{Error, Result, Value};

pub(super) fn field<'a>(record: &'a Value, key: &str) -> Option<&'a Value> {
    let Value::Object(values) = record else {
        return None;
    };
    values.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

pub(super) fn text<'a>(record: &'a Value, key: &str) -> Result<&'a str> {
    match field(record, key) {
        Some(Value::Text(value)) => Ok(value),
        _ => Err(Error::Unexpected),
    }
}

pub(super) fn number(record: &Value, key: &str) -> Result<u64> {
    match field(record, key) {
        Some(Value::Number(n)) if *n != 0 => Ok(*n),
        _ => Err(Error::Unexpected),
    }
}

pub(super) fn decode_hash(text: &str) -> Result<[u8; 32]> {
    if text.len() != 64
        || !text
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(Error::Unexpected);
    }
    let mut bytes = [0; 32];
    for (slot, hex) in bytes.iter_mut().zip(text.as_bytes().chunks_exact(2)) {
        *slot = u8::from_str_radix(std::str::from_utf8(hex).map_err(|_| Error::Unexpected)?, 16)
            .map_err(|_| Error::Unexpected)?;
    }
    Ok(bytes)
}
