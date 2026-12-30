use super::hits::{self, HitRegion};
use super::{VERSION, opaque, pixel_bytes, word};
use crate::wire::read_exact_message;
use crate::{Error, Failure, Grammar, Operation};
use std::io::{Read, Write};

const MAX_HIT_BYTES: usize = Grammar::Fixture.hit_bytes();
const FRAME: u8 = 2;
const DOCUMENT_ERROR: u8 = 3;
const LAYOUT_ERROR: u8 = 4;

#[derive(Debug, PartialEq, Eq)]
pub struct RasterFrame {
    pub width: u16,
    pub height: u16,
    pub rgba: Vec<u8>,
    pub hits: Vec<HitRegion>,
}

impl RasterFrame {
    pub const MAX_HITS: usize = Grammar::Fixture.hits();

    /// Return an untrusted reference at a viewport pixel, never a grant.
    pub fn hit_test(&self, x: u16, y: u16) -> Option<&str> {
        hits::test(&self.hits, x, y)
    }

    pub fn write(&self, mut output: impl Write, id: Operation) -> Result<(), Error> {
        if pixel_bytes(self.width, self.height)? != self.rgba.len() {
            return Err(Error::Limit);
        }
        opaque(&self.rgba)?;
        let hits = hits::encode(Grammar::Fixture, &self.hits, self.width, self.height)?;
        output.write_all(&id.header(VERSION, FRAME, 4 + self.rgba.len() + hits.len()))?;
        output.write_all(&self.width.to_le_bytes())?;
        output.write_all(&self.height.to_le_bytes())?;
        output.write_all(&self.rgba)?;
        output.write_all(&hits)?;
        Ok(())
    }

    pub fn write_failure(
        mut output: impl Write,
        id: Operation,
        reason: &Failure,
    ) -> Result<(), Error> {
        let tag = match reason {
            Failure::Document => DOCUMENT_ERROR,
            Failure::Layout => LAYOUT_ERROR,
        };
        output.write_all(&id.header(VERSION, tag, 0))?;
        Ok(())
    }

    pub fn read(
        mut input: impl Read,
        id: Operation,
        width: u16,
        height: u16,
    ) -> Result<Self, Error> {
        let (tag, size) = id.check(VERSION, &mut input)?;
        match tag {
            FRAME => {}
            DOCUMENT_ERROR | LAYOUT_ERROR => {
                if size != 0 {
                    return Err(Error::Malformed);
                }
                read_exact_message(input, &mut [])?;
                return Err(Error::Rejected(if tag == DOCUMENT_ERROR {
                    Failure::Document
                } else {
                    Failure::Layout
                }));
            }
            _ => return Err(Error::Unauthorized),
        }
        // INVARIANT: only the driver's dimensions determine the pixel allocation.
        // A different shape with the same area must also be rejected.
        let count = pixel_bytes(width, height)?;
        let extra = size.checked_sub(4 + count).ok_or(Error::Malformed)?;
        let mut metadata = [0; MAX_HIT_BYTES];
        let bytes = metadata.get_mut(..extra).ok_or(Error::Limit)?;
        let mut dimensions = [0; 4];
        input.read_exact(&mut dimensions)?;
        let mut shape = dimensions.as_slice();
        if word(&mut shape)? != width || word(&mut shape)? != height {
            return Err(Error::Malformed);
        }
        let mut rgba = vec![0; count];
        input.read_exact(&mut rgba)?;
        read_exact_message(input, bytes)?;
        opaque(&rgba)?;
        let hits = hits::decode(Grammar::Fixture, bytes, width, height)?;
        Ok(Self {
            width,
            height,
            rgba,
            hits,
        })
    }
}
