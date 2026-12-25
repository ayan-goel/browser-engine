use crate::frame::MAX_FRAME;
use crate::{Error, Failure, Frame};
use std::io::{Read, Write};

const V1: u8 = 1;
const LAYOUT: u8 = 1;
const FRAME: u8 = 2;
const DOCUMENT_ERROR: u8 = 3;
const LAYOUT_ERROR: u8 = 4;
pub(crate) const MAX_HTML: usize = 16 * 1024;
const MAX_WIDTH: u16 = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    tab: u64,
    document: u64,
    request: u64,
}

impl Operation {
    pub fn new(tab: u64, document: u64, request: u64) -> Result<Self, Error> {
        if [tab, document, request].contains(&0) {
            return Err(Error::Unauthorized);
        }
        Ok(Self {
            tab,
            document,
            request,
        })
    }

    pub fn ids(self) -> [u64; 3] {
        [self.tab, self.document, self.request]
    }

    pub(crate) fn header(self, version: u8, tag: u8, length: usize) -> [u8; 32] {
        let mut bytes = [0; 32];
        bytes[..3].copy_from_slice(&[b'B', b'E', version]);
        bytes[3] = tag;
        for (slot, id) in bytes[4..28]
            .as_chunks_mut::<8>()
            .0
            .iter_mut()
            .zip(self.ids())
        {
            slot.copy_from_slice(&id.to_le_bytes());
        }
        bytes[28..].copy_from_slice(&(length as u32).to_le_bytes());
        bytes
    }

    pub(crate) fn check(self, version: u8, input: &mut impl Read) -> Result<(u8, usize), Error> {
        let mut header = [0; 32];
        input.read_exact(&mut header)?;
        // INVARIANT: only a dedicated pipe and the independently assigned operation
        // authorize a message. The wire cannot choose its own document or peer.
        if header[..3] != [b'B', b'E', version] {
            return Err(Error::Malformed);
        }
        if header[4..28] != self.header(version, 0, 0)[4..28] {
            return Err(Error::Unauthorized);
        }
        let length = u32::from_le_bytes(header[28..].try_into().unwrap());
        Ok((header[3], length as usize))
    }
}

pub(crate) fn read_exact_message(mut input: impl Read, body: &mut [u8]) -> Result<(), Error> {
    input.read_exact(body)?;
    // Require EOF so a second message can never follow a valid prefix.
    if input.read(&mut [0])? != 0 {
        return Err(Error::Malformed);
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub width: u16,
    pub html: Vec<u8>,
}

impl Request {
    pub fn read(mut input: impl Read, expected: Operation) -> Result<Self, Error> {
        let (tag, length) = expected.check(V1, &mut input)?;
        if tag != LAYOUT {
            return Err(Error::Unauthorized);
        }
        let mut body = [0; MAX_HTML + 2];
        let data = body.get_mut(..length).ok_or(Error::Limit)?;
        read_exact_message(input, data)?;
        let (width, html) = data.split_first_chunk::<2>().ok_or(Error::Malformed)?;
        let width = u16::from_le_bytes(*width);
        Self::validate(width, html.len())?;
        Ok(Self {
            width,
            html: html.to_vec(),
        })
    }

    pub(crate) fn validate(width: u16, size: usize) -> Result<(), Error> {
        // Bound both sides before copying fixture bytes or entering layout.
        if !(1..=MAX_WIDTH).contains(&width) || size > MAX_HTML {
            return Err(Error::Limit);
        }
        Ok(())
    }

    pub fn write(&self, mut output: impl Write, id: Operation) -> Result<(), Error> {
        Self::validate(self.width, self.html.len())?;
        output.write_all(&id.header(V1, LAYOUT, self.html.len() + 2))?;
        output.write_all(&self.width.to_le_bytes())?;
        output.write_all(&self.html)?;
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub enum Reply {
    Frame(Frame),
    Failed(Failure),
}

impl Reply {
    pub fn read(mut input: impl Read, expected: Operation) -> Result<Self, Error> {
        let (tag, length) = expected.check(V1, &mut input)?;
        match tag {
            FRAME => {
                let mut body = [0; MAX_FRAME];
                let data = body.get_mut(..length).ok_or(Error::Limit)?;
                read_exact_message(input, data)?;
                Ok(Self::Frame(Frame::decode(data)?))
            }
            DOCUMENT_ERROR | LAYOUT_ERROR if length != 0 => Err(Error::Malformed),
            DOCUMENT_ERROR | LAYOUT_ERROR => {
                read_exact_message(input, &mut [])?;
                Ok(Self::Failed(if tag == DOCUMENT_ERROR {
                    Failure::Document
                } else {
                    Failure::Layout
                }))
            }
            _ => Err(Error::Unauthorized),
        }
    }

    pub fn write(&self, mut output: impl Write, id: Operation) -> Result<(), Error> {
        let mut body = [0; MAX_FRAME];
        let (tag, length) = match self {
            Self::Frame(frame) => (FRAME, frame.encode(&mut body)?),
            Self::Failed(Failure::Document) => (DOCUMENT_ERROR, 0),
            Self::Failed(Failure::Layout) => (LAYOUT_ERROR, 0),
        };
        output.write_all(&id.header(V1, tag, length))?;
        output.write_all(&body[..length])?;
        Ok(())
    }
}
