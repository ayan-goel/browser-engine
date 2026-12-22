use super::{Delivery, Error, MediaType, Subresource};
use std::io::{Read, Write};

pub(super) const TOTAL: usize = 1024 * 1024;
const VERSION: &[u8; 3] = b"BR\x01";

#[derive(Clone, Copy)]
pub(super) struct Id {
    pub tab: u64,
    pub document: u64,
    pub sequence: u64,
}

impl Id {
    pub fn first(tab: u64, document: u64) -> Result<Self, Error> {
        if tab == 0 || document == 0 {
            return Err(Error::Stale);
        }
        Ok(Self {
            tab,
            document,
            sequence: 1,
        })
    }

    pub fn next(self) -> Result<Self, Error> {
        // Count refusals too. Otherwise an endless series of failed lookups
        // could keep one generation active without consuming its byte budget.
        if self.sequence >= 65 {
            return Err(Error::Limit);
        }
        Ok(Self {
            sequence: self.sequence + 1,
            ..self
        })
    }

    fn header(self, tag: u8, length: usize) -> [u8; 32] {
        let mut bytes = [0; 32];
        bytes[..3].copy_from_slice(VERSION);
        bytes[3] = tag;
        bytes[4..12].copy_from_slice(&self.tab.to_le_bytes());
        bytes[12..20].copy_from_slice(&self.document.to_le_bytes());
        bytes[20..28].copy_from_slice(&self.sequence.to_le_bytes());
        bytes[28..].copy_from_slice(&(length as u32).to_le_bytes());
        bytes
    }

    fn read_header(self, input: &mut impl Read) -> Result<(u8, usize), Error> {
        let mut header = [0; 32];
        input.read_exact(&mut header)?;
        if &header[..3] != VERSION {
            return Err(Error::Malformed);
        }
        // INVARIANT: Only the dedicated pipe identifies the sender. Compare
        // the locally expected operation before trusting any payload length.
        if header[4..28] != self.header(0, 0)[4..28] {
            return Err(Error::Stale);
        }
        Ok((
            header[3],
            u32::from_le_bytes(header[28..].try_into().unwrap()) as usize,
        ))
    }

    fn check_request(self, kind: Option<Subresource>, len: usize) -> Result<(), Error> {
        if (self.sequence == 1) != kind.is_none() {
            return Err(Error::Malformed);
        }
        let cap = if kind.is_none() { 8192 } else { 256 };
        if !(1..=cap).contains(&len) {
            return Err(Error::Limit);
        }
        Ok(())
    }

    pub fn write_request(
        self,
        mut out: impl Write,
        kind: Option<Subresource>,
        name: &str,
    ) -> Result<(), Error> {
        self.check_request(kind, name.len())?;
        let tag = match kind {
            None => 1,
            Some(Subresource::Style) => 2,
            Some(Subresource::Image) => 3,
        };
        out.write_all(&self.header(tag, name.len()))?;
        out.write_all(name.as_bytes())?;
        out.flush()?;
        Ok(())
    }

    pub fn read_request(
        self,
        mut input: impl Read,
    ) -> Result<(Option<Subresource>, String), Error> {
        let (tag, length) = self.read_header(&mut input)?;
        let kind = match tag {
            1 => None,
            2 => Some(Subresource::Style),
            3 => Some(Subresource::Image),
            _ => return Err(Error::Malformed),
        };
        self.check_request(kind, length)?;
        let mut bytes = vec![0; length];
        input.read_exact(&mut bytes)?;
        Ok((
            kind,
            String::from_utf8(bytes).map_err(|_| Error::Malformed)?,
        ))
    }

    pub fn write_reply(
        self,
        mut out: impl Write,
        result: Result<Delivery, Error>,
    ) -> Result<(), Error> {
        let (tag, body) = match result {
            Ok(Delivery { media, body }) => {
                let tag = match media {
                    MediaType::Html => 4,
                    MediaType::Css => 5,
                    MediaType::Png => 6,
                    MediaType::Jpeg => 7,
                    MediaType::Gif => 8,
                };
                (tag, body)
            }
            Err(Error::Denied) => (9, vec![]),
            Err(Error::Missing) => (10, vec![]),
            Err(Error::Failed) => (11, vec![]),
            Err(Error::Limit) => (12, vec![]),
            Err(Error::Cancelled) => (13, vec![]),
            Err(other) => return Err(other),
        };
        out.write_all(&self.header(tag, body.len()))?;
        out.write_all(&body)?;
        out.flush()?;
        Ok(())
    }

    pub fn read_reply(
        self,
        mut input: impl Read,
        kind: Option<Subresource>,
        remaining: usize,
    ) -> Result<Delivery, Error> {
        let (tag, length) = self.read_header(&mut input)?;
        let media = match (tag, kind) {
            (4, None) => MediaType::Html,
            (5, Some(Subresource::Style)) => MediaType::Css,
            (6, Some(Subresource::Image)) => MediaType::Png,
            (7, Some(Subresource::Image)) => MediaType::Jpeg,
            (8, Some(Subresource::Image)) => MediaType::Gif,
            (9..=13, _) if length != 0 => return Err(Error::Malformed),
            (9, _) => return Err(Error::Denied),
            (10, _) => return Err(Error::Missing),
            (11, _) => return Err(Error::Failed),
            (12, _) => return Err(Error::Limit),
            (13, _) => return Err(Error::Cancelled),
            _ => return Err(Error::Malformed),
        };
        check_body(media, length, remaining)?;
        let mut body = vec![0; length];
        input.read_exact(&mut body)?;
        Ok(Delivery { media, body })
    }
}

pub(super) fn check_body(media: MediaType, length: usize, remaining: usize) -> Result<(), Error> {
    // Apply the renderer's tighter fixture limits to both ends of this pipe.
    // The complete raster packet still needs its own framing and name checks.
    let limit = match media {
        MediaType::Html => 16 * 1024,
        MediaType::Css => 64 * 1024,
        _ => TOTAL,
    };
    if length > limit.min(remaining) {
        return Err(Error::Limit);
    }
    Ok(())
}
