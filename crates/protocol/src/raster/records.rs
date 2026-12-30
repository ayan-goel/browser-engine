//! Named resource records shared by every packet version.
use super::{Resource, take, text, word};
use crate::{Error, Grammar};
use std::collections::BTreeMap;
use std::io::Write;

const SHEET: u8 = 1;
const IMAGE: u8 = 2;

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

fn check_name(grammar: Grammar, name: &str) -> Result<(), Error> {
    if name.len() > grammar.name() {
        return Err(Error::Limit);
    }
    if !grammar.names_resource(name) {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// Add the records to a payload prefix within the shared request ceiling.
pub(crate) fn size(
    grammar: Grammar,
    prefix: usize,
    resources: &BTreeMap<String, Resource>,
) -> Result<usize, Error> {
    if prefix > grammar.packet() || resources.len() > grammar.names() {
        return Err(Error::Limit);
    }
    let mut size = prefix;
    for (name, resource) in resources {
        check_name(grammar, name)?;
        size = (size + 7 + name.len())
            .checked_add(resource.fields().1.len())
            .filter(|&total| total <= grammar.packet())
            .ok_or(Error::Limit)?;
    }
    Ok(size)
}

pub(crate) fn write(
    mut output: impl Write,
    resources: &BTreeMap<String, Resource>,
) -> Result<(), Error> {
    for (name, resource) in resources {
        let (role, bytes) = resource.fields();
        output.write_all(&[role])?;
        output.write_all(&(name.len() as u16).to_le_bytes())?;
        output.write_all(&(bytes.len() as u32).to_le_bytes())?;
        output.write_all(name.as_bytes())?;
        output.write_all(bytes)?;
    }
    Ok(())
}

/// Validate the entire map in borrowed slices before copying any resource.
pub(crate) fn read(grammar: Grammar, mut data: &[u8]) -> Result<BTreeMap<String, Resource>, Error> {
    let mut entries = BTreeMap::new();
    while !data.is_empty() {
        if entries.len() == grammar.names() {
            return Err(Error::Limit);
        }
        let role = take(&mut data, 1)?[0];
        let key_len = usize::from(word(&mut data)?);
        let size = u32::from_le_bytes(take(&mut data, 4)?.try_into().unwrap());
        let key = text(take(&mut data, key_len)?)?;
        check_name(grammar, key)?;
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
    Ok(entries
        .into_iter()
        .map(|(key, resource)| {
            let value = match resource {
                Borrowed::Sheet(css) => Resource::Sheet(css.to_owned()),
                Borrowed::Image(bytes) => Resource::Image(bytes.to_vec()),
            };
            (key.to_owned(), value)
        })
        .collect())
}
