use super::contract::Contract;
use super::wire::{Id, URL_LIMIT};
use super::{Delivery, Error, MediaType, Subresource, Url};
use resources::{Origin, page};
use std::io::{Read, Write};

pub(super) struct Content {
    pub style_blocks: u8,
    pub url: Url,
    pub media: MediaType,
    pub body: Vec<u8>,
}

// The upper two bits bind even an empty error to the pending role.
// Requests never set either bit, so a reflected frame cannot be a reply.
// Scripts and data share the bits of a sheet. Their own codes below and the
// sequence number tell them apart.
fn role_bits(role: Option<Subresource>) -> u8 {
    match role {
        None => 0x40,
        Some(Subresource::Style | Subresource::Script | Subresource::Code | Subresource::Data) => {
            0x80
        }
        Some(Subresource::Image) => 0xc0,
    }
}

impl Id {
    pub(super) fn write_reply(
        self,
        mut out: impl Write,
        role: Option<Subresource>,
        result: Result<Content, Error>,
    ) -> Result<(), Error> {
        let tag = role_bits(role);
        match result {
            Ok(content) => {
                let media = match content.media {
                    // Use distinct tags so an older peer cannot silently
                    // render a restricted document with no policy.
                    MediaType::Html if self.contract == Contract::Public => {
                        match content.style_blocks {
                            bits @ 0..=3 => 21 + bits,
                            bits if bits & !3 == page::SEARCH => 32 + (bits & 3),
                            bits if bits & !3 == page::INLINE => 40 + (bits & 3),
                            bits if bits & !3 == page::INLINE | page::SEARCH => 44 + (bits & 3),
                            _ => return Err(Error::Malformed),
                        }
                    }
                    MediaType::Html => 4,
                    MediaType::Css => 5,
                    MediaType::Png => 6,
                    MediaType::Jpeg => 7,
                    MediaType::Gif => 8,
                    MediaType::Svg => 25,
                    MediaType::Webp => 27,
                    MediaType::Script => 28,
                    MediaType::Json => 29,
                    MediaType::Text => 30,
                };
                let url = content.url.document_key().as_bytes();
                let length = 2 + url.len() + content.body.len();
                out.write_all(&self.header(tag | media, length))?;
                out.write_all(&(url.len() as u16).to_le_bytes())?;
                out.write_all(url)?;
                out.write_all(&content.body)?;
            }
            Err(Error::Moved(url)) if self.contract == Contract::Public => {
                let url = url.as_str().as_bytes();
                out.write_all(&self.header(tag | 26, url.len()))?;
                out.write_all(url)?;
            }
            Err(error) => {
                let code = match error {
                    Error::Denied => 9,
                    Error::Missing | Error::HttpStatus(_) => 10,
                    Error::Policy => 11,
                    Error::Limit => 12,
                    Error::Cancelled => 13,
                    Error::Timeout => 14,
                    Error::Certificate => 15,
                    Error::Transport => 16,
                    Error::Protocol => 17,
                    Error::Malformed => return Err(error),
                    Error::Stale => 18,
                    Error::Dns if self.contract == Contract::Public => 19,
                    Error::Oversize if self.contract == Contract::Public => 20,
                    // INVARIANT: The child reduces failures to its contract
                    // first. Never write a code the other end must refuse.
                    Error::Dns | Error::Oversize => return Err(error),
                    Error::Moved(_) | Error::Io(_) | Error::Untrusted | Error::Cleanup { .. } => {
                        return Err(error);
                    }
                };
                let status = match error {
                    Error::Missing => Some(404),
                    Error::HttpStatus(code) => Some(code),
                    _ => None,
                };
                out.write_all(&self.header(tag | code, if status.is_some() { 2 } else { 0 }))?;
                if let Some(status) = status {
                    out.write_all(&status.to_le_bytes())?;
                }
            }
        }
        out.flush()?;
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn read_reply(
        self,
        input: impl Read,
        role: Option<Subresource>,
        remaining: usize,
        initial: &Origin,
    ) -> Result<Delivery, Error> {
        self.read_receipt(input, role, remaining, initial)
            .map(|(receipt, _)| receipt)
    }

    pub(super) fn read_receipt(
        self,
        mut input: impl Read,
        role: Option<Subresource>,
        remaining: usize,
        initial: &Origin,
    ) -> Result<(Delivery, u8), Error> {
        let (tag, length) = self.read_header(&mut input)?;
        if tag & 0xc0 != role_bits(role) || (self.sequence == 1) != role.is_none() {
            return Err(Error::Malformed);
        }
        let mut blocks = 0;
        let media = match (tag & 0x3f, role) {
            (4, None) if self.contract == Contract::Fixture => MediaType::Html,
            (code @ 21..=24, None) if self.contract == Contract::Public => {
                blocks = code - 21;
                MediaType::Html
            }
            (code @ 32..=35, None) if self.contract == Contract::Public => {
                blocks = page::SEARCH | (code - 32);
                MediaType::Html
            }
            (code @ 40..=43, None) if self.contract == Contract::Public => {
                blocks = page::INLINE | (code - 40);
                MediaType::Html
            }
            (code @ 44..=47, None) if self.contract == Contract::Public => {
                blocks = page::INLINE | page::SEARCH | (code - 44);
                MediaType::Html
            }
            (28, Some(Subresource::Script | Subresource::Code)) => MediaType::Script,
            (29, Some(Subresource::Data)) => MediaType::Json,
            (30, Some(Subresource::Data)) => MediaType::Text,
            (5, Some(Subresource::Style)) => MediaType::Css,
            (6, Some(Subresource::Image)) => MediaType::Png,
            (7, Some(Subresource::Image)) => MediaType::Jpeg,
            (8, Some(Subresource::Image)) => MediaType::Gif,
            (25, Some(Subresource::Image)) if self.contract == Contract::Public => MediaType::Svg,
            (27, Some(Subresource::Image)) if self.contract == Contract::Public => MediaType::Webp,
            (26, None) if self.contract == Contract::Public => {
                return Err(Error::Moved(self.read_move(input, length, initial)?));
            }
            (10, _) if length == 2 => return Err(Error::status(read_u16(&mut input)?)),
            (9..=20, _) if length != 0 => return Err(Error::Malformed),
            (9, _) => return Err(Error::Denied),
            (11, _) => return Err(Error::Policy),
            (12, _) => return Err(Error::Limit),
            (13, _) => return Err(Error::Cancelled),
            (14, _) => return Err(Error::Timeout),
            (15, _) => return Err(Error::Certificate),
            (16, _) => return Err(Error::Transport),
            (17, _) => return Err(Error::Protocol),
            (18, _) => return Err(Error::Stale),
            (19, None) if self.contract == Contract::Public => return Err(Error::Dns),
            (20, Some(_)) if self.contract == Contract::Public => return Err(Error::Oversize),
            _ => return Err(Error::Malformed),
        };
        // Even a maximum URL cannot account for excess payload. Bound the
        // frame before reading the prefix and both fields before allocating.
        let limits = self.contract;
        limits.check_body(media, length.saturating_sub(URL_LIMIT + 2), remaining)?;
        if length < 3 {
            return Err(Error::Malformed);
        }
        let url_len = usize::from(read_u16(&mut input)?);
        if !(1..=URL_LIMIT).contains(&url_len) || url_len + 2 > length {
            return Err(Error::Malformed);
        }
        let size = length - 2 - url_len;
        limits.check_body(media, size, remaining)?;
        let mut bytes = vec![0; url_len];
        input.read_exact(&mut bytes)?;
        let name = std::str::from_utf8(&bytes).map_err(|_| Error::Malformed)?;
        let final_url = Url::parse(name).map_err(|_| Error::Malformed)?;
        // A redirect may change the path. A forged base must never install
        // a new authority or change the interpretation of subsequent names.
        // A part names no base, so a public one may end on another host.
        let bound = self.contract == Contract::Fixture || role.is_none();
        if final_url.document_key() != name
            || (bound && final_url.origin() != initial)
            || self.contract.admit(&final_url).is_err()
        {
            return Err(Error::Malformed);
        }
        let mut body = vec![0; size];
        input.read_exact(&mut body)?;
        Ok((
            Delivery {
                tab: self.tab,
                document: self.document,
                sequence: self.sequence,
                role,
                final_url,
                media,
                body,
            },
            blocks,
        ))
    }
}

impl Id {
    /// Only a suggestion. The owner opens it like an address the person
    /// typed, with a new child that has seen nothing of this one.
    fn read_move(self, mut input: impl Read, length: usize, from: &Origin) -> Result<Url, Error> {
        if !(1..=URL_LIMIT).contains(&length) {
            return Err(Error::Malformed);
        }
        let mut bytes = vec![0; length];
        input.read_exact(&mut bytes)?;
        let name = std::str::from_utf8(&bytes).map_err(|_| Error::Malformed)?;
        let url = Url::parse(name).map_err(|_| Error::Malformed)?;
        if url.origin() == from || self.contract.admit(&url).is_err() {
            return Err(Error::Malformed);
        }
        Ok(url)
    }
}

fn read_u16(input: &mut impl Read) -> Result<u16, Error> {
    let mut bytes = [0; 2];
    input.read_exact(&mut bytes)?;
    Ok(u16::from_le_bytes(bytes))
}
