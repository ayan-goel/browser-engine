use super::{Error, MediaType, Subresource};
use std::io::{Read, Write};

pub(super) const ATTEMPTS: u64 = 64;
pub(super) const TOTAL: usize = 1024 * 1024;
pub(super) const URL_LIMIT: usize = 8192;
pub(super) const REFERENCE_LIMIT: usize = 256;
const VERSION: &[u8; 3] = b"BR\x02";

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
        if self.sequence > ATTEMPTS {
            return Err(Error::Limit);
        }
        Ok(Self {
            sequence: self.sequence + 1,
            ..self
        })
    }

    pub(super) fn header(self, tag: u8, length: usize) -> [u8; 32] {
        let mut bytes = [0; 32];
        bytes[..3].copy_from_slice(VERSION);
        bytes[3] = tag;
        bytes[4..12].copy_from_slice(&self.tab.to_le_bytes());
        bytes[12..20].copy_from_slice(&self.document.to_le_bytes());
        bytes[20..28].copy_from_slice(&self.sequence.to_le_bytes());
        bytes[28..].copy_from_slice(&(length as u32).to_le_bytes());
        bytes
    }

    pub(super) fn read_header(self, input: &mut impl Read) -> Result<(u8, usize), Error> {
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
        let cap = if kind.is_none() {
            URL_LIMIT
        } else {
            REFERENCE_LIMIT
        };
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
