use super::{MAX_NAME, VERSION, path, pixel_bytes, take, text, word};
use crate::wire::{MAX_HTML, read_exact_message};
use crate::{Error, Operation};
use std::collections::BTreeMap;
use std::io::{Read, Write};

const RENDER: u8 = 1;
const SHEET: u8 = 1;
const IMAGE: u8 = 2;
const MAX_REQUEST: usize = 1 << 20;
const MAX_RESOURCES: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resource {
    Sheet(String),
    Image(Vec<u8>),
}

enum Borrowed<'a> {
    Sheet(&'a str),
    Image(&'a [u8]),
}

impl Resource {
    fn fields(&self) -> (u8, &[u8]) {
        match self {
            Self::Sheet(css) => (SHEET, css.as_bytes()),
            Self::Image(bytes) => (IMAGE, bytes),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RasterRequest {
    pub width: u16,
    pub height: u16,
    pub html: Vec<u8>,
    /// Exact HTML attribute strings, including any leading "./".
    pub resources: BTreeMap<String, Resource>,
}

fn check_name(name: &str) -> Result<(), Error> {
    if name.len() > MAX_NAME {
        return Err(Error::Limit);
    }
    if !path(name) {
        return Err(Error::Malformed);
    }
    Ok(())
}

impl RasterRequest {
    pub(crate) fn payload_len(&self) -> Result<usize, Error> {
        pixel_bytes(self.width, self.height)?;
        if self.html.len() > MAX_HTML || self.resources.len() > MAX_RESOURCES {
            return Err(Error::Limit);
        }
        let mut size = 6 + self.html.len();
        for (name, resource) in &self.resources {
            check_name(name)?;
            size = (size + 7 + name.len())
                .checked_add(resource.fields().1.len())
                .filter(|&total| total <= MAX_REQUEST)
                .ok_or(Error::Limit)?;
        }
        Ok(size)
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
        for (name, resource) in &self.resources {
            let (role, bytes) = resource.fields();
            output.write_all(&[role])?;
            output.write_all(&(name.len() as u16).to_le_bytes())?;
            output.write_all(&(bytes.len() as u32).to_le_bytes())?;
            output.write_all(name.as_bytes())?;
            output.write_all(bytes)?;
        }
        Ok(())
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
        if size > MAX_REQUEST {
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
        let mut entries = BTreeMap::new();
        while !data.is_empty() {
            if entries.len() == MAX_RESOURCES {
                return Err(Error::Limit);
            }
            let role = take(&mut data, 1)?[0];
            let key_len = usize::from(word(&mut data)?);
            let size = u32::from_le_bytes(take(&mut data, 4)?.try_into().unwrap());
            let key = text(take(&mut data, key_len)?)?;
            check_name(key)?;
            let bytes = take(&mut data, size as usize)?;
            let resource = match role {
                SHEET => Borrowed::Sheet(text(bytes)?),
                IMAGE => Borrowed::Image(bytes),
                _ => return Err(Error::Unauthorized),
            };
            if entries.insert(key, resource).is_some() {
                return Err(Error::Malformed);
            }
        }
        let resources = entries
            .into_iter()
            .map(|(key, resource)| {
                let value = match resource {
                    Borrowed::Sheet(css) => Resource::Sheet(css.to_owned()),
                    Borrowed::Image(bytes) => Resource::Image(bytes.to_vec()),
                };
                (key.to_owned(), value)
            })
            .collect();
        Ok(Self {
            width,
            height,
            html: html.to_vec(),
            resources,
        })
    }
}
