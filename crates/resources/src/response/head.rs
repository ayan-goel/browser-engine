use super::{BODY_LIMIT, HttpError, Phase, Response, coding::Coding};

pub(super) fn status(line: &str) -> Result<u16, HttpError> {
    let (code, reason) = line
        .strip_prefix("HTTP/1.1 ")
        .and_then(|rest| rest.split_once(' '))
        .ok_or(HttpError::InvalidStatus)?;
    // Informational messages and protocol switches need a different lifecycle.
    if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_digit()) || !valid_text(reason) {
        return Err(HttpError::InvalidStatus);
    }
    code.parse()
        .ok()
        .filter(|code| (200..=599).contains(code))
        .ok_or(HttpError::InvalidStatus)
}

pub(super) fn field(line: &str, fields: &mut Vec<(String, String)>) -> Result<(), HttpError> {
    // The byte ceiling alone would still permit thousands of tiny allocations.
    if fields.len() == 100 {
        return Err(HttpError::FieldLimit);
    }
    let (name, value) = line.split_once(':').ok_or(HttpError::InvalidHeader)?;
    if name.is_empty() || !name.bytes().all(token) || !valid_text(value) {
        return Err(HttpError::InvalidHeader);
    }
    fields.push((
        name.to_ascii_lowercase(),
        value.trim_matches([' ', '\t']).into(),
    ));
    Ok(())
}

pub(super) fn token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)
}

fn valid_text(value: &str) -> bool {
    value.bytes().all(|b| matches!(b, b'\t' | b' '..=b'~'))
}

pub(super) fn framing(response: &Response) -> Result<(Phase, Coding), HttpError> {
    let mut coding = Coding::default();
    let mut length = None;
    let mut chunked = false;
    // INVARIANT: Never pick a winner among conflicting framing instructions.
    // Even identical repeated lengths are outside this single-response subset.
    for (name, value) in &response.headers {
        match name.as_str() {
            "content-length" if !chunked && length.is_none() => {
                if !value.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(HttpError::InvalidFraming);
                }
                length = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| HttpError::InvalidFraming)?,
                );
            }
            "transfer-encoding"
                if !chunked && length.is_none() && value.eq_ignore_ascii_case("chunked") =>
            {
                chunked = true;
            }
            "content-length" | "transfer-encoding" => return Err(HttpError::InvalidFraming),
            "content-encoding" => coding.declare(value)?,
            "trailer" => return Err(HttpError::UnsupportedTrailer),
            _ => (),
        }
    }
    // A 304 length describes a selected representation, never a payload.
    match response.status {
        204 if length.is_none() && !chunked => return Ok((Phase::Done, Coding::Absent)),
        205 if length == Some(0) => return Ok((Phase::Done, Coding::Absent)),
        304 if !chunked => return Ok((Phase::Done, Coding::Absent)),
        204 | 205 | 304 => return Err(HttpError::InvalidFraming),
        _ => (),
    }
    let phase = match length {
        Some(0) => Phase::Done,
        Some(n) if n <= BODY_LIMIT => Phase::Fixed(n),
        Some(_) => return Err(HttpError::BodyLimit),
        None if chunked => Phase::Size,
        None => return Err(HttpError::InvalidFraming),
    };
    Ok((phase, coding))
}

pub(super) fn security(
    response: &Response,
    phase: Phase,
    coding: &Coding,
) -> Result<(), HttpError> {
    if response.status != 200 {
        return Err(HttpError::InvalidStatus);
    }
    // A publisher must send one uncompressed representation. A redirect,
    // even on the same host, is outside the fixed endpoint contract.
    let mut declared = response
        .headers
        .iter()
        .filter(|(name, _)| name == "content-encoding");
    if !matches!(coding, Coding::Absent | Coding::Identity) || declared.nth(1).is_some() {
        return Err(HttpError::UnsupportedEncoding);
    }
    match phase {
        Phase::Done | Phase::Fixed(0) => Err(HttpError::InvalidFraming),
        Phase::Fixed(n) if n > super::SECURITY_LIMIT => Err(HttpError::BodyLimit),
        _ => Ok(()),
    }
}
