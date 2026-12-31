use super::{BODY_LIMIT, HttpError, Phase, Response, coding::Coding};

#[derive(Default)]
pub(super) struct Limits {
    hints_left: u8,
    fields: usize,
    /// Accept the deviations that ordinary servers rely on. Framing stays
    /// unambiguous because each connection carries exactly one response.
    pub(super) public: bool,
    /// HTTP/1.0 closes by default, so nothing may follow on its connection.
    pub(super) old: bool,
}

/// Public pages with long policies and many cookies pass the fixture's 100.
const PUBLIC_FIELDS: usize = 256;

impl Limits {
    pub(super) fn public() -> Self {
        // Bound even empty hint blocks independently of the byte ceiling.
        Self {
            hints_left: 4,
            fields: 0,
            public: true,
            old: false,
        }
    }

    pub(super) fn status(&mut self, line: &str) -> Result<u16, HttpError> {
        let rest = line
            .strip_prefix("HTTP/1.1 ")
            .or_else(|| line.strip_prefix("HTTP/1.0 ").filter(|_| self.public))
            .ok_or(HttpError::InvalidStatus)?;
        self.old = line.starts_with("HTTP/1.0");
        let (code, reason) = match rest.split_once(' ') {
            Some(parts) => parts,
            None if self.public => (rest, ""),
            None => return Err(HttpError::InvalidStatus),
        };
        if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_digit()) || !self.text(reason) {
            return Err(HttpError::InvalidStatus);
        }
        match code.parse() {
            Ok(103) if self.hints_left > 0 => {
                self.hints_left -= 1;
                Ok(103)
            }
            Ok(status @ 200..=599) => Ok(status),
            _ => Err(HttpError::InvalidStatus),
        }
    }

    fn text(&self, value: &str) -> bool {
        // Servers put UTF-8 in reasons and values. No value reaches a log or
        // a request, so only control characters stay refused.
        value
            .chars()
            .all(|c| matches!(c, '\t' | ' '..='~') || (self.public && !c.is_control()))
    }

    pub(super) fn field(&mut self, line: &str, response: &mut Response) -> Result<(), HttpError> {
        // Count discarded hint fields too. Fragmentation and informational
        // blocks must never buy another hundred fields.
        if self.fields == if self.public { PUBLIC_FIELDS } else { 100 } {
            return Err(HttpError::FieldLimit);
        }
        self.fields += 1;
        let (name, value) = line.split_once(':').ok_or(HttpError::InvalidHeader)?;
        if name.is_empty() || !name.bytes().all(token) || !self.text(value) {
            return Err(HttpError::InvalidHeader);
        }
        if response.status == 103 {
            // No hint can set framing, policy, state or a fetch destination.
            // Drop it here so even a final redirect cannot inherit it.
            return Ok(());
        }
        response.headers.push((
            name.to_ascii_lowercase(),
            value.trim_matches([' ', '\t']).into(),
        ));
        Ok(())
    }
}

pub(super) fn token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)
}

pub(super) fn framing(response: &Response, public: bool) -> Result<(Phase, Coding), HttpError> {
    let mut coding = Coding::default();
    let mut length = None;
    let mut chunked = false;
    // INVARIANT: Never pick a winner among conflicting framing instructions.
    // Even identical repeated lengths are outside this single-response subset.
    for (name, value) in &response.headers {
        match name.as_str() {
            // Chunks delimit the body by themselves and take precedence.
            "content-length" if public && chunked => {}
            "transfer-encoding" if public && !chunked && value.eq_ignore_ascii_case("chunked") => {
                chunked = true;
                length = None;
            }
            "content-length" if public && length.is_some_and(|n| value.parse() == Ok(n)) => {}
            "trailer" if public => {}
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
        204 | 205 | 304 if public => return Ok((Phase::Done, Coding::Absent)),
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
        // The peer ends such a body with an authenticated close.
        None if public => Phase::UntilClose,
        None => return Err(HttpError::InvalidFraming),
    };
    Ok((phase, coding))
}

/// Whether another request may follow this complete response.
///
/// INVARIANT: Stricter than what one response may use. Two framings or a
/// doubtful length could end this message at another byte than the server
/// meant, and its rest would answer the next request.
pub(super) fn reusable(response: &Response) -> bool {
    let count = |name: &str| response.headers.iter().filter(|h| h.0 == name).count();
    let closes = response.headers.iter().any(|(name, value)| {
        name == "connection"
            && value
                .split(',')
                .any(|token| !token.trim_ascii().eq_ignore_ascii_case("keep-alive"))
    });
    !closes
        && count("upgrade") == 0
        && count("content-length") + count("transfer-encoding") == 1
        && !matches!(response.status, 204 | 205 | 304)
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
