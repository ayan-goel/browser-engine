use super::{HttpError, Phase, head::token};

pub(super) fn size(line: &str, remaining: usize) -> Result<Phase, HttpError> {
    let digits = line.bytes().take_while(u8::is_ascii_hexdigit).count();
    let (hex, extensions) = line.split_at(digits);
    let size = usize::from_str_radix(hex, 16).map_err(|_| HttpError::InvalidChunk)?;
    if size > remaining {
        return Err(HttpError::BodyLimit);
    }
    // Extensions have no semantic effect here. Validate the full grammar so
    // ignoring them cannot hide a bad size or ambiguous line boundary.
    validate_extensions(extensions.as_bytes())?;
    if size == 0 {
        Ok(Phase::Trailer)
    } else {
        Ok(Phase::Chunk(size))
    }
}

fn validate_extensions(mut bytes: &[u8]) -> Result<(), HttpError> {
    while !bytes.is_empty() {
        let after_separator = trim(bytes)
            .strip_prefix(b";")
            .ok_or(HttpError::InvalidChunk)?;
        bytes = after_token(trim(after_separator))?;
        if let Some(value) = trim(bytes).strip_prefix(b"=") {
            let value = trim(value);
            bytes = if let Some(quoted) = value.strip_prefix(b"\"") {
                after_quote(quoted)?
            } else {
                after_token(value)?
            };
        }
    }
    Ok(())
}

fn trim(bytes: &[u8]) -> &[u8] {
    let count = bytes
        .iter()
        .take_while(|&&b| matches!(b, b' ' | b'\t'))
        .count();
    &bytes[count..]
}

fn after_token(bytes: &[u8]) -> Result<&[u8], HttpError> {
    let count = bytes.iter().take_while(|&&b| token(b)).count();
    if count == 0 {
        return Err(HttpError::InvalidChunk);
    }
    Ok(&bytes[count..])
}

fn after_quote(bytes: &[u8]) -> Result<&[u8], HttpError> {
    let mut escaped = false;
    for (index, &byte) in bytes.iter().enumerate() {
        match byte {
            b'"' if !escaped => return Ok(&bytes[index + 1..]),
            b'\\' if !escaped => escaped = true,
            b'\t' | b' '..=b'~' => escaped = false,
            _ => return Err(HttpError::InvalidChunk),
        }
    }
    Err(HttpError::InvalidChunk)
}
