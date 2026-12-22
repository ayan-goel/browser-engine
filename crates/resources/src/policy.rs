mod date;
mod metadata;

use std::{collections::HashSet, fmt};

use crate::{Get, HttpError, RequestError, ResponseDecoder, Subresource};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum StaticError {
    Framing(HttpError),
    Status(u16),
    Policy,
    MediaType,
    Location,
    Request(RequestError),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum MediaType {
    Html,
    Css,
    Png,
    Gif,
    Jpeg,
}

pub enum StaticResponse {
    Redirect(Get),
    Content { media: MediaType, body: Vec<u8> },
}

// Bodies may contain private data even when a test fails.
impl fmt::Debug for StaticResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Redirect(get) => f.debug_tuple("Redirect").field(get).finish(),
            Self::Content { media, body } => f
                .debug_struct("Content")
                .field("media", media)
                .field("body_len", &body.len())
                .finish(),
        }
    }
}

impl ResponseDecoder {
    /// Classify one complete controlled HTTP response. A redirect is a fresh
    /// plan that must pass pinning again before any request bytes are available.
    pub fn finish_static(self, request: &Get) -> Result<StaticResponse, StaticError> {
        let response = self.finish().map_err(StaticError::Framing)?;
        let redirect = match response.status {
            200 => false,
            301 | 302 | 303 | 307 | 308 => true,
            code => return Err(StaticError::Status(code)),
        };
        let mut seen = HashSet::new();
        let mut content_type = None;
        let mut location = None;
        // INVARIANT: Check even redirect metadata before planning another hop.
        // An unknown field could require enforcement the offline broker lacks.
        for (name, value) in &response.headers {
            let first = seen.insert(name);
            match name.as_str() {
                "content-length" | "transfer-encoding" | "content-encoding" if first => (),
                "connection" if first && value.eq_ignore_ascii_case("close") => (),
                "x-content-type-options" if first && value.eq_ignore_ascii_case("nosniff") => (),
                "content-type" if first => content_type = Some(value.as_str()),
                "content-type" => return Err(StaticError::MediaType),
                "location" if first && redirect && !value.is_empty() => location = Some(value),
                "location" => return Err(StaticError::Location),
                _ if first && !redirect && metadata::inert(name, value) => (),
                _ => return Err(StaticError::Policy),
            }
        }
        if redirect {
            let next = request
                .redirect(location.ok_or(StaticError::Location)?)
                .map_err(StaticError::Request)?;
            return Ok(StaticResponse::Redirect(next));
        }
        let media = content_type
            .and_then(|value| media_type(request.kind(), value))
            .ok_or(StaticError::MediaType)?;
        Ok(StaticResponse::Content {
            media,
            body: response.body,
        })
    }
}

fn media_type(kind: Option<Subresource>, value: &str) -> Option<MediaType> {
    // Never infer type from the path or bytes. Image validity and pixel
    // budgets remain the responsibility of the document's image decoder.
    let value = value.to_ascii_lowercase();
    let mut parts = value.split(';');
    let mime = parts.next()?.trim_end();
    let media = match (kind, mime) {
        (None, "text/html") => MediaType::Html,
        (Some(Subresource::Style), "text/css") => MediaType::Css,
        (Some(Subresource::Image), "image/png") => MediaType::Png,
        (Some(Subresource::Image), "image/gif") => MediaType::Gif,
        (Some(Subresource::Image), "image/jpeg") => MediaType::Jpeg,
        _ => return None,
    };
    let Some(parameter) = parts.next() else {
        return Some(media);
    };
    if kind == Some(Subresource::Image) || parts.next().is_some() {
        return None;
    }
    // Tolerate historical horizontal whitespace at the separators only.
    // Removing it inside a token or quotes could change the declared encoding.
    let (name, charset) = parameter.split_once('=')?;
    (name.trim_ascii() == "charset" && matches!(charset.trim_ascii(), "utf-8" | "\"utf-8\""))
        .then_some(media)
}
