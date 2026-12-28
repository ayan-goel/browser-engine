//! Frame pixels per CSS pixel, in tenths (ADR 249).
use super::{PageRequest, Tag};
use crate::{Error, Operation, wire::read_exact_message};
use std::io::{Read, Write};

/// From half size to three times the size on a display with doubled pixels.
/// A window counts frame pixels at every scale, so no ceiling moves.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Scale(u8);

impl Scale {
    pub const ONE: Self = Self(10);

    pub fn new(tenths: u8) -> Option<Self> {
        (5..=60).contains(&tenths).then_some(Self(tenths))
    }

    pub fn tenths(self) -> u8 {
        self.0
    }

    pub fn factor(self) -> f64 {
        f64::from(self.0) / 10.
    }

    /// Whole CSS columns that fit in a frame. INVARIANT: Both scans and the
    /// raster lay the page out at this width, or a media query could ask for
    /// an image that the frame hides. A leftover sliver shows the canvas.
    pub fn columns(self, width: u16) -> u32 {
        (u32::from(width) * 10 / u32::from(self.0)).max(1)
    }
}

impl PageRequest {
    /// The ordinary request behind one byte that says how densely to draw.
    /// Its own tag keeps an older reader from taking it for a plain one.
    pub fn write_scaled(
        &self,
        mut output: impl Write,
        id: Operation,
        scale: Scale,
    ) -> Result<(), Error> {
        self.write_position(&mut output, id, scale, None)
    }

    pub fn write_panned(
        &self,
        output: impl Write,
        id: Operation,
        scale: Scale,
        left: u32,
    ) -> Result<(), Error> {
        if left > super::MAX_EXTENT {
            return Err(Error::Limit);
        }
        self.write_position(output, id, scale, Some(left))
    }

    fn write_position(
        &self,
        mut output: impl Write,
        id: Operation,
        scale: Scale,
        left: Option<u32>,
    ) -> Result<(), Error> {
        let mut plain = Vec::new();
        self.write(&mut plain, id)?;
        let payload = &plain[super::HEADER..];
        let size = payload.len() + 1 + if left.is_some() { 4 } else { 0 };
        // The byte counts against the same ceiling as the rest.
        if size > crate::raster::records::MAX_REQUEST {
            return Err(Error::Limit);
        }
        let tag = if left.is_some() {
            Tag::Panned
        } else {
            Tag::Scaled
        };
        output.write_all(&id.header(super::VERSION, tag as u8, size))?;
        output.write_all(&[scale.0])?;
        if let Some(x) = left {
            output.write_all(&x.to_le_bytes())?;
        }
        output.write_all(payload)?;
        Ok(())
    }

    pub fn read_scaled(mut input: impl Read, id: Operation) -> Result<(Self, Scale), Error> {
        let (page, scale, _) = Self::read_position(&mut input, id, false)?;
        Ok((page, scale))
    }

    pub(crate) fn read_position(
        mut input: impl Read,
        id: Operation,
        panned: bool,
    ) -> Result<(Self, Scale, Option<u32>), Error> {
        let (tag, size) = id.check(super::VERSION, &mut input)?;
        let expected = if panned { Tag::Panned } else { Tag::Scaled };
        if tag != expected as u8 {
            return Err(Error::Unauthorized);
        }
        if size == 0 {
            return Err(Error::Malformed);
        }
        if size > crate::raster::records::MAX_REQUEST {
            return Err(Error::Limit);
        }
        let mut packet = vec![0; size];
        read_exact_message(input, &mut packet)?;
        let scale = Scale::new(packet[0]).ok_or(Error::Limit)?;
        let mut body = &packet[1..];
        let mut left = None;
        if panned {
            let mut position = [0; 4];
            body.read_exact(&mut position)?;
            let x = u32::from_le_bytes(position);
            if x > super::MAX_EXTENT {
                return Err(Error::Limit);
            }
            left = Some(x);
        }
        Ok((Self::decode(body)?, scale, left))
    }
}
