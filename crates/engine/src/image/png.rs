//! Noninterlaced PNG with one byte per sample. Ignore ancillary metadata
//! without expanding it or applying display-dependent color transformations.

mod inflate;
mod rows;
#[cfg(test)]
mod tests;

use super::{DecodeError, Expansion, Image, rgba_len};
use DecodeError::{Limit, Malformed, Unsupported};

type Result<T> = std::result::Result<T, DecodeError>;
pub(super) const SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

#[cfg(test)]
fn decode(bytes: &[u8], remaining: usize) -> Result<Image> {
    decode_with(bytes, remaining, |_, _| Ok(()))
}

pub(super) fn decode_with(
    bytes: &[u8],
    remaining: usize,
    check: impl FnOnce(usize, Expansion) -> Result<()>,
) -> Result<Image> {
    let mut chunks = &bytes[SIGNATURE.len()..];
    let (b"IHDR", mut header) = chunk(&mut chunks)? else {
        return Err(Malformed);
    };
    let width = u32::from_be_bytes(*four(&mut header)?);
    let height = u32::from_be_bytes(*four(&mut header)?);
    let [depth, color, compression, filter, interlace] = *header else {
        return Err(Malformed);
    };
    let size = rgba_len(width, height, remaining)?;
    if (depth, compression, filter, interlace) != (8, 0, 0, 0) {
        return Err(Unsupported);
    }
    let mut format = Format::new(color)?;
    let filtered = (width as usize * format.channels + 1) * height as usize;
    check(size, Expansion::PngFilteredBytes(filtered))?;
    let compressed = image_data(chunks, &mut format)?;
    let rgba = rows::decode(&compressed, format, width as usize, size, filtered)?;
    Ok(Image {
        width,
        height,
        rgba,
    })
}

struct Format<'a> {
    color: u8,
    channels: usize,
    palette: &'a [u8],
    transparency: &'a [u8],
}

impl Format<'_> {
    fn new(color: u8) -> Result<Self> {
        let channels = match color {
            0 | 3 => 1,
            2 => 3,
            4 => 2,
            6 => 4,
            _ => return Err(Unsupported),
        };
        Ok(Self {
            color,
            channels,
            palette: &[],
            transparency: &[],
        })
    }

    fn valid_transparency(&self, data: &[u8]) -> bool {
        match self.color {
            0 => matches!(data, [0, _]),
            2 => matches!(data, [0, _, 0, _, 0, _]),
            3 => !data.is_empty() && data.len() <= self.palette.len() / 3,
            _ => false,
        }
    }
}

fn image_data<'a>(mut chunks: &'a [u8], format: &mut Format<'a>) -> Result<Vec<u8>> {
    // The encoded budget bounds this single join even if every IDAT chunk
    // contains just one byte. Never allocate from a claimed chunk length.
    let mut stream = Vec::new();
    stream
        .try_reserve_exact(chunks.len())
        .map_err(|_| Limit("allocation"))?;
    let mut started = false;
    let mut ended = false;
    loop {
        let (tag, data) = chunk(&mut chunks)?;
        if started && tag != b"IDAT" {
            ended = true;
        }
        match tag {
            b"PLTE" => {
                if started
                    || !format.palette.is_empty()
                    || !format.transparency.is_empty()
                    || matches!(format.color, 0 | 4)
                    || !(3..=768).contains(&data.len())
                    || !data.len().is_multiple_of(3)
                {
                    return Err(Malformed);
                }
                format.palette = data;
            }
            b"tRNS" => {
                if started || !format.transparency.is_empty() || !format.valid_transparency(data) {
                    return Err(Malformed);
                }
                format.transparency = data;
            }
            b"IDAT" => {
                if ended || format.color == 3 && format.palette.is_empty() {
                    return Err(Malformed);
                }
                started = true;
                stream.extend_from_slice(data);
            }
            b"IEND" if started && data.is_empty() && chunks.is_empty() => return Ok(stream),
            b"IHDR" | b"IEND" => return Err(Malformed),
            b"acTL" | b"fcTL" | b"fdAT" => return Err(Unsupported),
            _ if tag[0].is_ascii_uppercase() => return Err(Unsupported),
            _ => {}
        }
    }
}

fn four<'a>(bytes: &mut &'a [u8]) -> Result<&'a [u8; 4]> {
    let (word, rest) = bytes.split_first_chunk().ok_or(Malformed)?;
    *bytes = rest;
    Ok(word)
}

fn chunk<'a>(chunks: &mut &'a [u8]) -> Result<(&'a [u8; 4], &'a [u8])> {
    let length = u32::from_be_bytes(*four(chunks)?);
    let tag = four(chunks)?;
    let data = chunks.split_off(..length as usize).ok_or(Malformed)?;
    let expected = u32::from_be_bytes(*four(chunks)?);
    if !tag.iter().all(u8::is_ascii_alphabetic)
        || !tag[2].is_ascii_uppercase()
        || crc(tag, data) != expected
    {
        return Err(Malformed);
    }
    Ok((tag, data))
}

fn crc(tag: &[u8], data: &[u8]) -> u32 {
    let mut crc = ::inflate::Crc32::default();
    for &byte in tag.iter().chain(data) {
        crc.update(byte);
    }
    crc.value()
}
