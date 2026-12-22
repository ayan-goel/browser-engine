use super::{MAX_EXTENT, Tag, VERSION, Window, title};
use crate::raster::{
    hits::{self, HitRegion, MAX_HIT_BYTES},
    opaque,
};
use crate::wire::read_exact_message;
use crate::{Error, Failure, Operation};
use std::io::{Read, Write};

const FIXED: usize = Window::BYTES + 4 + 2;

#[derive(Debug, PartialEq, Eq)]
pub struct PageFrame {
    pub window: Window,
    /// Whole rows of the document, independent of this window.
    pub content_height: u32,
    /// Plain text for a tab label. Empty when the page has no title.
    pub title: String,
    pub rgba: Vec<u8>,
    /// Frame coordinates. The offset is already subtracted.
    pub hits: Vec<HitRegion>,
}

/// Decode a typed failure and consume its message. Other tags pass through.
pub(super) fn failure(tag: u8, size: usize, input: impl Read) -> Result<(), Error> {
    let reason = match tag {
        t if t == Tag::Document as u8 => Failure::Document,
        t if t == Tag::Layout as u8 => Failure::Layout,
        _ => return Ok(()),
    };
    if size != 0 {
        return Err(Error::Malformed);
    }
    read_exact_message(input, &mut [])?;
    Err(Error::Rejected(reason))
}

impl PageFrame {
    /// Return an untrusted reference at a frame pixel, never a grant.
    pub fn hit_test(&self, x: u16, y: u16) -> Option<&str> {
        hits::test(&self.hits, x, y)
    }

    /// The largest reply for a window, including its header.
    pub fn max_reply(window: Window) -> Result<usize, Error> {
        Ok(32 + FIXED + title::MAX_BYTES + window.pixel_bytes()? + MAX_HIT_BYTES)
    }

    pub fn write(&self, mut output: impl Write, id: Operation) -> Result<(), Error> {
        if self.window.pixel_bytes()? != self.rgba.len() || self.content_height > MAX_EXTENT {
            return Err(Error::Limit);
        }
        opaque(&self.rgba)?;
        title::check(&self.title)?;
        let hits = hits::encode(&self.hits, self.window.width, self.window.height)?;
        let size = FIXED + self.title.len() + self.rgba.len() + hits.len();
        output.write_all(&id.header(VERSION, Tag::Frame as u8, size))?;
        output.write_all(&self.window.encode())?;
        output.write_all(&self.content_height.to_le_bytes())?;
        output.write_all(&(self.title.len() as u16).to_le_bytes())?;
        output.write_all(self.title.as_bytes())?;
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
            Failure::Document => Tag::Document,
            Failure::Layout => Tag::Layout,
        };
        output.write_all(&id.header(VERSION, tag as u8, 0))?;
        Ok(())
    }

    pub fn read(mut input: impl Read, id: Operation, window: Window) -> Result<Self, Error> {
        let (tag, size) = id.check(VERSION, &mut input)?;
        failure(tag, size, &mut input)?;
        if tag != Tag::Frame as u8 {
            return Err(Error::Unauthorized);
        }
        // INVARIANT: Only the driver's window determines the pixel allocation.
        // Bound the remaining metadata before reading any of the body.
        let count = window.pixel_bytes()?;
        let extra = size.checked_sub(FIXED + count).ok_or(Error::Malformed)?;
        if extra > title::MAX_BYTES + MAX_HIT_BYTES {
            return Err(Error::Limit);
        }
        let mut shape = [0; Window::BYTES];
        input.read_exact(&mut shape)?;
        // Another offset has the same length. Comparing the whole window
        // stops one part of a page from standing in for another.
        if Window::decode(&shape) != window {
            return Err(Error::Malformed);
        }
        let mut word = [0; 4];
        input.read_exact(&mut word)?;
        let content_height = u32::from_le_bytes(word);
        if content_height > MAX_EXTENT {
            return Err(Error::Limit);
        }
        let mut word = [0; 2];
        input.read_exact(&mut word)?;
        let length = usize::from(u16::from_le_bytes(word));
        // Split the declared remainder between both fields before allocating.
        let regions = extra.checked_sub(length).ok_or(Error::Malformed)?;
        if length > title::MAX_BYTES || regions > MAX_HIT_BYTES {
            return Err(Error::Limit);
        }
        let mut label = vec![0; length];
        input.read_exact(&mut label)?;
        let title = String::from_utf8(label).map_err(|_| Error::Malformed)?;
        title::check(&title)?;
        let mut rgba = vec![0; count];
        input.read_exact(&mut rgba)?;
        let mut metadata = vec![0; regions];
        read_exact_message(input, &mut metadata)?;
        opaque(&rgba)?;
        Ok(Self {
            window,
            content_height,
            title,
            rgba,
            hits: hits::decode(&metadata, window.width, window.height)?,
        })
    }
}
