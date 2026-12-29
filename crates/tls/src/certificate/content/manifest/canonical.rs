//! Canonical Remote Settings JSON for a full collection, never a partial
//! changeset. Unsupported values are refused before signature verification.
use super::{Error, Result, Value, field, number, text};
use crate::certificate::transparency::list::json::{self, MAX_BYTES};

pub(super) fn collection(bytes: &[u8], version: u64) -> Result<(Vec<Value>, Vec<u8>)> {
    payload(json::parse(bytes).map_err(|_| Error::Unexpected)?, version)
}

pub(super) fn payload(value: Value, version: u64) -> Result<(Vec<Value>, Vec<u8>)> {
    let Value::Array(mut records) = value else {
        return Err(Error::Unexpected);
    };
    if records.is_empty() || version == 0 || version > (1 << 53) - 1 {
        return Err(Error::Unexpected);
    }
    for record in &mut records {
        let id = text(record, "id")?;
        if id.is_empty()
            || id.len() > 128
            || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || number(record, "last_modified")? > version
        {
            return Err(Error::Unexpected);
        }
        // Tombstones require reconstructing a local dataset. Do not sign
        // a subset or silently treat a deletion as a live record.
        if let Some(deleted) = field(record, "deleted") {
            if !matches!(deleted, Value::Flag(false)) {
                return Err(Error::Unexpected);
            }
            if let Value::Object(fields) = record {
                fields.retain(|(name, _)| name != "deleted");
            }
        }
    }
    // Every id was checked above, and duplicates cannot be resolved by
    // trusting the server's input order.
    records.sort_unstable_by(|a, b| text(a, "id").unwrap().cmp(text(b, "id").unwrap()));
    if records
        .windows(2)
        .any(|pair| text(&pair[0], "id") == text(&pair[1], "id"))
    {
        return Err(Error::Unexpected);
    }
    let mut output = br#"{"collection":"security-state/cert-revocations","data":["#.to_vec();
    for (index, record) in records.iter_mut().enumerate() {
        if index > 0 {
            output.push(b',');
        }
        append(record, &mut output)?;
    }
    output.extend(format!("],\"last_modified\":\"{version}\"}}").as_bytes());
    if output.len() > MAX_BYTES {
        return Err(Error::Limit);
    }
    Ok((records, output))
}

fn append(value: &mut Value, output: &mut Vec<u8>) -> Result<()> {
    // The source reader already bounds nesting depth, text and item count.
    match value {
        Value::Flag(b) => output.extend(b.to_string().as_bytes()),
        Value::Number(n) if *n < (1 << 53) => output.extend(n.to_string().as_bytes()),
        Value::Number(_) => return Err(Error::Unexpected),
        Value::Text(s) => quoted(s, output)?,
        Value::Array(items) => {
            output.push(b'[');
            for (i, item) in items.iter_mut().enumerate() {
                if i != 0 {
                    output.push(b',');
                }
                append(item, output)?;
            }
            output.push(b']');
        }
        Value::Object(fields) => {
            fields.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            output.push(b'{');
            for (i, (key, item)) in fields.iter_mut().enumerate() {
                if i != 0 {
                    output.push(b',');
                }
                quoted(key, output)?;
                output.push(b':');
                append(item, output)?;
            }
            output.push(b'}');
        }
    }
    if output.len() > MAX_BYTES {
        return Err(Error::Limit);
    }
    Ok(())
}

fn quoted(text: &str, output: &mut Vec<u8>) -> Result<()> {
    output.push(b'"');
    for byte in text.bytes() {
        // This schema needs printable ASCII. Never guess at Unicode
        // ordering or alternate spellings of control characters.
        match byte {
            b'\\' | b'"' => output.push(b'\\'),
            32..=126 => (),
            _ => return Err(Error::Unexpected),
        }
        output.push(byte);
    }
    output.push(b'"');
    Ok(())
}
