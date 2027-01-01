use super::{Tag, VERSION, Window};
use crate::raster::{records, take};
use crate::wire::read_exact_message;
use crate::{Error, Grammar, Operation, Resource};
use std::collections::BTreeMap;
use std::io::{Read, Write};

const PREFIX: usize = Window::BYTES + 1 + 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRequest {
    pub window: Window,
    /// Trusted response policy. Bit 0 blocks style elements and bit 1
    /// blocks style attributes on every pass, including a fresh raster.
    pub style_blocks: u8,
    pub html: Vec<u8>,
    /// Exact HTML attribute strings, including any leading "./".
    pub resources: BTreeMap<String, Resource>,
}

fn check_policy(bits: u8) -> Result<(), Error> {
    // Unknown restrictions cannot safely be treated as permission.
    if bits & !3 != 0 {
        return Err(Error::Unauthorized);
    }
    Ok(())
}

impl PageRequest {
    pub(crate) fn inline_policy(&self) -> engine::css::InlinePolicy {
        engine::css::InlinePolicy {
            block_elements: self.style_blocks & 1 != 0,
            block_attributes: self.style_blocks & 2 != 0,
            sheets_checked: false,
        }
    }

    pub const MAX_HTML: usize = resources::page::HTML;

    pub(crate) fn payload_len(&self) -> Result<usize, Error> {
        self.window.pixel_bytes()?;
        check_policy(self.style_blocks)?;
        if self.html.len() > Self::MAX_HTML {
            return Err(Error::Limit);
        }
        records::size(Grammar::Page, PREFIX + self.html.len(), &self.resources)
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
        output.write_all(&[self.style_blocks])?;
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
        if size > Grammar::Page.packet() {
            return Err(Error::Limit);
        }
        let mut packet = vec![0; size];
        read_exact_message(input, &mut packet)?;
        Self::decode(&packet)
    }

    /// The body after the header. The caller has bounded its length.
    pub(super) fn decode(mut data: &[u8]) -> Result<Self, Error> {
        let window = Window::decode(take(&mut data, Window::BYTES)?.try_into().unwrap());
        window.pixel_bytes()?;
        let style_blocks = take(&mut data, 1)?[0];
        check_policy(style_blocks)?;
        let length = u32::from_le_bytes(take(&mut data, 4)?.try_into().unwrap());
        // Compare in 64 bits so a 32-bit guest cannot truncate the claim.
        if u64::from(length) > Self::MAX_HTML as u64 {
            return Err(Error::Limit);
        }
        let html = take(&mut data, length as usize)?;
        let resources = records::read(Grammar::Page, data)?;
        Ok(Self {
            window,
            style_blocks,
            html: html.to_vec(),
            resources,
        })
    }
}
