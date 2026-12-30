use super::records;
use super::{VERSION, pixel_bytes, take, word};
use crate::wire::{MAX_HTML, read_exact_message};
use crate::{Error, Grammar, Operation};
use std::collections::BTreeMap;
use std::io::{Read, Write};

const RENDER: u8 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resource {
    Sheet(String),
    Image(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RasterRequest {
    pub width: u16,
    pub height: u16,
    pub html: Vec<u8>,
    /// Exact HTML attribute strings, including any leading "./".
    pub resources: BTreeMap<String, Resource>,
}

impl RasterRequest {
    pub(crate) fn payload_len(&self) -> Result<usize, Error> {
        pixel_bytes(self.width, self.height)?;
        if self.html.len() > MAX_HTML {
            return Err(Error::Limit);
        }
        records::size(Grammar::Fixture, 6 + self.html.len(), &self.resources)
    }

    pub fn write(&self, output: impl Write, id: Operation) -> Result<(), Error> {
        self.write_as(output, id, VERSION, RENDER)
    }

    pub(crate) fn write_as(
        &self,
        mut output: impl Write,
        id: Operation,
        version: u8,
        tag: u8,
    ) -> Result<(), Error> {
        output.write_all(&id.header(version, tag, self.payload_len()?))?;
        for value in [self.width, self.height, self.html.len() as u16] {
            output.write_all(&value.to_le_bytes())?;
        }
        output.write_all(&self.html)?;
        records::write(output, &self.resources)
    }

    pub fn read(input: impl Read, id: Operation) -> Result<Self, Error> {
        Self::read_as(input, id, VERSION, RENDER)
    }

    pub(crate) fn read_as(
        mut input: impl Read,
        id: Operation,
        version: u8,
        role: u8,
    ) -> Result<Self, Error> {
        let (tag, size) = id.check(version, &mut input)?;
        if tag != role {
            return Err(Error::Unauthorized);
        }
        if size > Grammar::Fixture.packet() {
            return Err(Error::Limit);
        }
        // Only the bounded packet gets storage up front. Validate the entire
        // map in borrowed slices before copying any resource into the request.
        let mut packet = vec![0; size];
        read_exact_message(input, &mut packet)?;
        let mut data = packet.as_slice();
        let width = word(&mut data)?;
        let height = word(&mut data)?;
        pixel_bytes(width, height)?;
        let length = usize::from(word(&mut data)?);
        if length > MAX_HTML {
            return Err(Error::Limit);
        }
        let html = take(&mut data, length)?;
        let resources = records::read(Grammar::Fixture, data)?;
        Ok(Self {
            width,
            height,
            html: html.to_vec(),
            resources,
        })
    }
}
