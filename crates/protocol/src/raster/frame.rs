use super::{VERSION, local_target, pixel_bytes, take, text, word};
use crate::wire::read_exact_message;
use crate::{Error, Failure, Operation};
use std::io::{Read, Write};

const FRAME: u8 = 2;
const DOCUMENT_ERROR: u8 = 3;
const LAYOUT_ERROR: u8 = 4;
const MAX_HIT_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HitRegion {
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    /// An inert foreground item still blocks hits on earlier items.
    pub target: Option<String>,
}

impl HitRegion {
    fn validate(&self, width: u16, height: u16) -> Result<(), Error> {
        if self.left >= self.right
            || self.right > width
            || self.top >= self.bottom
            || self.bottom > height
        {
            return Err(Error::Limit);
        }
        if self
            .target
            .as_deref()
            .is_some_and(|value| !local_target(value))
        {
            return Err(Error::Malformed);
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RasterFrame {
    pub width: u16,
    pub height: u16,
    pub rgba: Vec<u8>,
    pub hits: Vec<HitRegion>,
}

fn opaque(bytes: &[u8]) -> Result<(), Error> {
    if bytes.iter().skip(3).step_by(4).any(|&alpha| alpha != 255) {
        return Err(Error::Malformed);
    }
    Ok(())
}

impl RasterFrame {
    pub const MAX_HITS: usize = 1024;

    /// Return an untrusted reference at a viewport pixel, never a grant.
    pub fn hit_test(&self, x: u16, y: u16) -> Option<&str> {
        self.hits
            .iter()
            .rev()
            .find(|r| (r.left..r.right).contains(&x) && (r.top..r.bottom).contains(&y))
            .and_then(|r| r.target.as_deref())
    }

    pub fn write(&self, mut output: impl Write, id: Operation) -> Result<(), Error> {
        if pixel_bytes(self.width, self.height)? != self.rgba.len()
            || self.hits.len() > Self::MAX_HITS
        {
            return Err(Error::Limit);
        }
        opaque(&self.rgba)?;
        let mut storage = [0; MAX_HIT_BYTES];
        let mut remaining = storage.as_mut_slice();
        for hit in &self.hits {
            hit.validate(self.width, self.height)?;
            let name = hit.target.as_deref().unwrap_or("");
            for n in [hit.left, hit.top, hit.right, hit.bottom, name.len() as u16] {
                remaining
                    .write_all(&n.to_le_bytes())
                    .map_err(|_| Error::Limit)?;
            }
            remaining
                .write_all(name.as_bytes())
                .map_err(|_| Error::Limit)?;
        }
        let used = MAX_HIT_BYTES - remaining.len();
        output.write_all(&id.header(VERSION, FRAME, 4 + self.rgba.len() + used))?;
        output.write_all(&self.width.to_le_bytes())?;
        output.write_all(&self.height.to_le_bytes())?;
        output.write_all(&self.rgba)?;
        output.write_all(&storage[..used])?;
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
        let mut data: &[u8] = bytes;
        let mut hits = Vec::new();
        while !data.is_empty() {
            if hits.len() == Self::MAX_HITS {
                return Err(Error::Limit);
            }
            let left = word(&mut data)?;
            let top = word(&mut data)?;
            let right = word(&mut data)?;
            let bottom = word(&mut data)?;
            let size = usize::from(word(&mut data)?);
            if size > super::MAX_NAME {
                return Err(Error::Limit);
            }
            let name = text(take(&mut data, size)?)?;
            let target = (!name.is_empty()).then(|| name.to_owned());
            let hit = HitRegion {
                left,
                top,
                right,
                bottom,
                target,
            };
            hit.validate(width, height)?;
            hits.push(hit);
        }
        Ok(Self {
            width,
            height,
            rgba,
            hits,
        })
    }
}
