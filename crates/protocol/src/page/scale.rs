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
        let mut plain = Vec::new();
        self.write(&mut plain, id)?;
        let payload = &plain[super::HEADER..];
        let size = payload.len() + 1;
        // The byte counts against the same ceiling as the rest.
        if size > crate::raster::records::MAX_REQUEST {
            return Err(Error::Limit);
        }
        output.write_all(&id.header(super::VERSION, Tag::Scaled as u8, size))?;
        output.write_all(&[scale.0])?;
        output.write_all(payload)?;
        Ok(())
    }

    pub fn read_scaled(mut input: impl Read, id: Operation) -> Result<(Self, Scale), Error> {
        let (tag, size) = id.check(super::VERSION, &mut input)?;
        if tag != Tag::Scaled as u8 {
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
        Ok((Self::decode(&packet[1..])?, scale))
    }
}
