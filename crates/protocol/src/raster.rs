use crate::Error;

mod frame;
pub(crate) mod hits;
pub(crate) mod records;
mod request;
pub use frame::RasterFrame;
pub use hits::HitRegion;
pub use request::{RasterRequest, Resource};

const VERSION: u8 = 2;
const MAX_NAME: usize = 256;

pub(crate) fn pixel_bytes(width: u16, height: u16) -> Result<usize, Error> {
    // Validate both axes first. Even the largest reply needs at most 16 MiB
    // for its pixels and the product fits on a 32-bit host.
    if !(1..=2048).contains(&width) || !(1..=2048).contains(&height) {
        return Err(Error::Limit);
    }
    Ok(usize::from(width) * usize::from(height) * 4)
}

fn segment(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"-._~".contains(&byte)
}

pub(crate) fn path(name: &str) -> bool {
    let relative = name.strip_prefix('/').unwrap_or(name);
    !relative.is_empty()
        && relative
            .split('/')
            .all(|part| !part.is_empty() && part != ".." && part.bytes().all(segment))
}

/// A version suffix belongs to the resource key. Check the path alone
/// first so a query cannot introduce another authority or traversal.
pub(crate) fn resource_name(name: &str) -> bool {
    let Some((base, query)) = name.split_once('?') else {
        return path(name);
    };
    path(base) && !query.is_empty() && query.bytes().all(|b| segment(b) || b"=&+".contains(&b))
}

/// Strictly local syntax only. A reference remains untrusted even after
/// filtering. Only the driver can resolve it or authorize a navigation.
pub fn local_target(name: &str) -> bool {
    if name.len() > MAX_NAME {
        return false;
    }
    match name.split_once('#') {
        None => path(name),
        Some((prefix, fragment)) => {
            (prefix.is_empty() || path(prefix))
                && !fragment.is_empty()
                && fragment.bytes().all(segment)
        }
    }
}

pub(crate) fn take<'a>(bytes: &mut &'a [u8], size: usize) -> Result<&'a [u8], Error> {
    let (field, rest) = bytes.split_at_checked(size).ok_or(Error::Malformed)?;
    *bytes = rest;
    Ok(field)
}

pub(crate) fn word(bytes: &mut &[u8]) -> Result<u16, Error> {
    Ok(u16::from_le_bytes(take(bytes, 2)?.try_into().unwrap()))
}

pub(crate) fn text(bytes: &[u8]) -> Result<&str, Error> {
    std::str::from_utf8(bytes).map_err(|_| Error::Malformed)
}

pub(crate) fn opaque(bytes: &[u8]) -> Result<(), Error> {
    // Fold two pixels at a time without branching. The guest runs this over
    // every frame it sends and the host over every frame it accepts.
    let mask = u64::from_ne_bytes([0, 0, 0, 255, 0, 0, 0, 255]);
    let (pairs, rest) = bytes.as_chunks::<8>();
    let all = pairs
        .iter()
        .fold(mask, |all, pair| all & u64::from_ne_bytes(*pair));
    if all != mask || rest.get(3).is_some_and(|&alpha| alpha != 255) {
        return Err(Error::Malformed);
    }
    Ok(())
}
