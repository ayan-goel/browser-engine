use super::{Tag, VERSION, Window};
use crate::raster::{
    records::{self, MAX_REQUEST},
    take,
};
use crate::wire::read_exact_message;
use crate::{Error, Operation, Resource};
use std::collections::BTreeMap;
use std::io::{Read, Write};

const PREFIX: usize = Window::BYTES + 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRequest {
    pub window: Window,
    pub html: Vec<u8>,
    /// Exact HTML attribute strings, including any leading "./".
    pub resources: BTreeMap<String, Resource>,
}

impl PageRequest {
    pub const MAX_HTML: usize = 16 * 1024;

    pub(crate) fn payload_len(&self) -> Result<usize, Error> {
        self.window.pixel_bytes()?;
        if self.html.len() > Self::MAX_HTML {
            return Err(Error::Limit);
        }
        records::size(PREFIX + self.html.len(), &self.resources)
    }

    pub fn write(&self, output: impl Write, id: Operation) -> Result<(), Error> {
        self.write_as(output, id, Tag::Raster as u8)
    }

    pub(super) fn write_as(
        &self,
        mut output: impl Write,
        id: Operation,
        tag: u8,
    ) -> Result<(), Error> {
        output.write_all(&id.header(VERSION, tag, self.payload_len()?))?;
        output.write_all(&self.window.encode())?;
        output.write_all(&(self.html.len() as u32).to_le_bytes())?;
        output.write_all(&self.html)?;
        records::write(output, &self.resources)
    }

    pub fn read(input: impl Read, id: Operation) -> Result<Self, Error> {
        Self::read_as(input, id, Tag::Raster as u8)
    }

    pub(super) fn read_as(mut input: impl Read, id: Operation, role: u8) -> Result<Self, Error> {
        let (tag, size) = id.check(VERSION, &mut input)?;
        if tag != role {
            return Err(Error::Unauthorized);
        }
        if size > MAX_REQUEST {
            return Err(Error::Limit);
        }
        let mut packet = vec![0; size];
        read_exact_message(input, &mut packet)?;
        let mut data = packet.as_slice();
        let window = Window::decode(take(&mut data, Window::BYTES)?.try_into().unwrap());
        window.pixel_bytes()?;
        let length = u32::from_le_bytes(take(&mut data, 4)?.try_into().unwrap());
        // Compare in 64 bits so a 32-bit guest cannot truncate the claim.
        if u64::from(length) > Self::MAX_HTML as u64 {
            return Err(Error::Limit);
        }
        let html = take(&mut data, length as usize)?;
        let resources = records::read(data)?;
        Ok(Self {
            window,
            html: html.to_vec(),
            resources,
        })
    }
}
