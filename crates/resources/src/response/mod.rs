mod budget;
mod chunk;
mod coding;
mod head;

use std::fmt;

pub use budget::DocumentBudget;

const BODY_LIMIT: usize = 8 * 1024 * 1024;
const SECURITY_LIMIT: usize = 4 << 20;
const METADATA_LIMIT: usize = 64 * 1024;
/// Chunk framing counts as metadata, and streaming servers send small chunks.
const PUBLIC_METADATA: usize = 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HttpError {
    InvalidLine,
    InvalidStatus,
    InvalidHeader,
    FieldLimit,
    MetadataLimit,
    UnsupportedEncoding,
    InvalidEncoding,
    InvalidFraming,
    InvalidChunk,
    UnsupportedTrailer,
    BodyLimit,
    DecodedLimit,
    DocumentLimit,
    Truncated,
    Surplus,
    Cancelled,
}

/// Field names are lowercase. Separate occurrences retain their wire order.
/// A framed response still requires content and security policy checks.
#[derive(Default)]
pub struct Response {
    pub status: u16,
    /// Original wire fields, including encoded length and coding.
    pub headers: Vec<(String, String)>,
    /// Decoded bytes. Do not reapply the wire content coding.
    pub body: Vec<u8>,
}

impl fmt::Debug for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Response")
            .field("status", &self.status)
            .field("body_len", &self.body.len())
            .finish_non_exhaustive()
    }
}

pub struct ResponseDecoder(Result<Parser, HttpError>);

impl Default for ResponseDecoder {
    fn default() -> Self {
        Self::new()
    }
}

impl ResponseDecoder {
    pub fn new() -> Self {
        Self(Ok(Parser::default()))
    }

    pub(crate) fn public_page() -> Self {
        Self(Ok(Parser {
            limits: head::Limits::public(),
            ..Parser::default()
        }))
    }

    /// Security lists require exact publisher bytes. Refuse encodings,
    /// redirects and excessive sizes before buffering a response body.
    pub fn security_file() -> Self {
        Self(Ok(Parser {
            security: true,
            ..Parser::default()
        }))
    }

    /// Returns true at the only legal message boundary. Surplus bytes are fatal,
    /// even if they arrive in a later call.
    pub fn push(&mut self, bytes: &[u8]) -> Result<bool, HttpError> {
        self.push_for_document(bytes, &mut DocumentBudget::default())
    }

    /// Share the same budget across all reads and requests for one document.
    pub fn push_for_document(
        &mut self,
        bytes: &[u8],
        budget: &mut DocumentBudget,
    ) -> Result<bool, HttpError> {
        let parser = self.0.as_mut().map_err(|&mut error| error)?;
        if let Err(error) = parser.consume(bytes, budget) {
            // INVARIANT: Failures release partial bytes and cannot be resumed.
            self.0 = Err(error);
            return Err(error);
        }
        Ok(matches!(parser.phase, Phase::Done))
    }

    pub fn headers_received(&self) -> bool {
        self.0
            .as_ref()
            .is_ok_and(|parser| !matches!(parser.phase, Phase::Status | Phase::Fields))
    }

    /// The response is complete and its connection can carry another one.
    pub(crate) fn reusable(&self) -> bool {
        self.0.as_ref().is_ok_and(|parser| {
            matches!(parser.phase, Phase::Done)
                && parser.limits.public
                && !parser.limits.old
                && head::reusable(&parser.response)
        })
    }

    /// Not one byte of a response has been processed.
    pub(crate) fn untouched(&self) -> bool {
        self.0
            .as_ref()
            .is_ok_and(|parser| parser.metadata == 0 && matches!(parser.phase, Phase::Status))
    }

    pub fn cancel(&mut self) {
        if self.0.is_ok() {
            self.0 = Err(HttpError::Cancelled);
        }
    }

    pub fn finish(self) -> Result<Response, HttpError> {
        let mut parser = self.0?;
        match parser.phase {
            Phase::Done => {}
            // INVARIANT: The transport calls this only after the message or
            // an authenticated close. A cut connection never gets here.
            Phase::UntilClose => parser.payload.finish()?,
            _ => return Err(HttpError::Truncated),
        }
        if parser.security && parser.response.body.is_empty() {
            return Err(HttpError::InvalidFraming);
        }
        Ok(parser.response)
    }
}

#[derive(Default)]
struct Parser {
    security: bool,
    limits: head::Limits,
    phase: Phase,
    response: Response,
    payload: coding::Payload,
    metadata: usize,
    line: Vec<u8>,
}

#[derive(Clone, Copy, Default)]
enum Phase {
    #[default]
    Status,
    Fields,
    Fixed(usize),
    Size,
    Chunk(usize),
    ChunkEnd,
    Trailer,
    /// Only a public body can end with the connection itself.
    UntilClose,
    Done,
}

impl Parser {
    fn consume(&mut self, mut bytes: &[u8], budget: &mut DocumentBudget) -> Result<(), HttpError> {
        while !bytes.is_empty() {
            match self.phase {
                Phase::Done => return Err(HttpError::Surplus),
                Phase::UntilClose => {
                    if bytes.len() > self.payload.remaining() {
                        return Err(HttpError::BodyLimit);
                    }
                    self.payload.push(bytes, &mut self.response.body, budget)?;
                    bytes = &[];
                }
                Phase::Fixed(remaining) | Phase::Chunk(remaining) => {
                    let count = remaining.min(bytes.len());
                    self.payload
                        .push(&bytes[..count], &mut self.response.body, budget)?;
                    bytes = &bytes[count..];
                    let left = remaining - count;
                    self.phase = match (self.phase, left) {
                        (Phase::Fixed(_), 0) => Phase::Done,
                        (Phase::Fixed(_), _) => Phase::Fixed(left),
                        (_, 0) => Phase::ChunkEnd,
                        _ => Phase::Chunk(left),
                    };
                }
                _ => {
                    self.line_byte(bytes[0])?;
                    bytes = &bytes[1..];
                }
            }
            // HTTP may end before the compressed stream or its checksum.
            // Never signal a legal boundary until both formats agree.
            if matches!(self.phase, Phase::Done) {
                self.payload.finish()?;
            }
        }
        Ok(())
    }

    fn line_byte(&mut self, byte: u8) -> Result<(), HttpError> {
        // Charge delimiters and chunk extensions too. Otherwise arbitrarily
        // many framing bytes could be processed for a tiny payload.
        let limit = if self.limits.public {
            PUBLIC_METADATA
        } else {
            METADATA_LIMIT
        };
        if self.metadata == limit {
            return Err(HttpError::MetadataLimit);
        }
        self.metadata += 1;
        if self.line.last() == Some(&b'\r') {
            if byte != b'\n' {
                return Err(HttpError::InvalidLine);
            }
            self.line.pop();
            self.phase = self.next_phase()?;
            self.line.clear();
        } else if byte == b'\n' {
            return Err(HttpError::InvalidLine);
        } else {
            self.line.push(byte);
        }
        Ok(())
    }

    fn next_phase(&mut self) -> Result<Phase, HttpError> {
        let line = String::from_utf8_lossy(&self.line);
        if !self.limits.public && matches!(line, std::borrow::Cow::Owned(_)) {
            return Err(HttpError::InvalidLine);
        }
        let line = &*line;
        match self.phase {
            Phase::Status => {
                self.response.status = self.limits.status(line)?;
                Ok(Phase::Fields)
            }
            // Hints are bodyless. Keep waiting for final headers under
            // the same deadline, metadata budget and request identity.
            Phase::Fields if line.is_empty() && self.response.status == 103 => Ok(Phase::Status),
            Phase::Fields if line.is_empty() => {
                let (phase, coding) = head::framing(&self.response, self.limits.public)?;
                if self.security {
                    head::security(&self.response, phase, &coding)?;
                }
                self.payload = coding::Payload::new(coding);
                Ok(phase)
            }
            Phase::Fields => {
                self.limits.field(line, &mut self.response)?;
                Ok(Phase::Fields)
            }
            Phase::Size if self.security => {
                // Identity coding makes the received length the exact cost.
                let remaining = SECURITY_LIMIT
                    .checked_sub(self.response.body.len())
                    .ok_or(HttpError::BodyLimit)?;
                chunk::size(line, remaining)
            }
            Phase::Size => chunk::size(line, self.payload.remaining()),
            Phase::ChunkEnd if line.is_empty() => Ok(Phase::Size),
            Phase::ChunkEnd => Err(HttpError::InvalidChunk),
            Phase::Trailer if line.is_empty() => Ok(Phase::Done),
            // Late fields cannot change a response that is already decided.
            Phase::Trailer if self.limits.public => Ok(Phase::Trailer),
            Phase::Trailer => Err(HttpError::UnsupportedTrailer),
            _ => unreachable!("only line phases dispatch a completed line"),
        }
    }
}
