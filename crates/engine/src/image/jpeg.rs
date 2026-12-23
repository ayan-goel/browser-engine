//! Huffman JPEG decoding for bounded, document-owned images.

mod entropy;
mod header;
mod progressive;
#[cfg(test)]
mod progressive_tests;
#[cfg(test)]
mod samples;
#[cfg(test)]
mod tests;
mod transform;

use super::{DecodeError, Expansion, Image, rgba_len};
use DecodeError::{Limit, Malformed, Unsupported};
use entropy::Bits;
use header::Frame;
use transform::rgb;

type Result<T> = std::result::Result<T, DecodeError>;

pub(super) const SIGNATURE: &[u8; 2] = &[0xff, 0xd8];

#[cfg(test)]
fn decode(bytes: &[u8], remaining: usize) -> Result<Image> {
    decode_with(bytes, remaining, |_, _| Ok(()))
}

pub(super) fn decode_with(
    bytes: &[u8],
    remaining: usize,
    check: impl FnOnce(usize, Expansion) -> Result<()>,
) -> Result<Image> {
    let (frame, tables, mut data) = header::parse(bytes)?;
    if frame.progressive {
        return progressive::decode(frame, tables, data, remaining, check);
    }
    let channels = tables.baseline(&frame, segment(&mut data)?)?;
    let size = rgba_len(frame.width, frame.height, remaining)?;
    check(size, Expansion::JpegBlocks(frame.blocks()))?;

    let mut bits = Bits::new(data);
    let mut dc = [0; 3];
    let mut units = 0;
    let mut restart = 0;
    let image = frame.render(size, |channel, first| {
        if first {
            if frame.interval != 0 && units == frame.interval {
                bits.marker(0xd0 + restart)?;
                restart = (restart + 1) % 8;
                dc = [0; 3];
                units = 0;
            }
            units += 1;
        }
        channels[channel].block(&mut bits, &mut dc[channel])
    })?;
    bits.finish()?;
    Ok(image)
}

impl Frame<'_> {
    fn columns(&self) -> usize {
        (self.width as usize).div_ceil(8 * self.horizontal)
    }

    fn unit_len(&self) -> usize {
        self.horizontal * self.vertical + self.count - 1
    }

    fn blocks(&self) -> usize {
        // Called after rgba_len validates both axes. Include all padded
        // blocks because interleaved scans must consume them even at edges.
        self.columns() * (self.height as usize).div_ceil(8 * self.vertical) * self.unit_len()
    }

    fn render(
        &self,
        size: usize,
        mut next: impl FnMut(usize, bool) -> Result<[u8; 64]>,
    ) -> Result<Image> {
        let mut rgba = Vec::new();
        rgba.try_reserve_exact(size)
            .map_err(|_| Limit("allocation"))?;
        rgba.resize(size, 0);
        let width = self.width as usize;
        let height = self.height as usize;

        // Both paths supply complete units in scan order. Only the first
        // luma block may start a new baseline restart interval.
        for top in (0..height).step_by(8 * self.vertical) {
            for left in (0..width).step_by(8 * self.horizontal) {
                let mut luma = [[0; 64]; 4];
                for (i, block) in luma[..self.horizontal * self.vertical]
                    .iter_mut()
                    .enumerate()
                {
                    *block = next(0, i == 0)?;
                }
                let (cb, cr) = if self.count == 3 {
                    (next(1, false)?, next(2, false)?)
                } else {
                    ([128; 64], [128; 64])
                };

                for y in 0..(height - top).min(8 * self.vertical) {
                    for x in 0..(width - left).min(8 * self.horizontal) {
                        let block = &luma[y / 8 * self.horizontal + x / 8];
                        let value = block[y % 8 * 8 + x % 8];
                        let sample = y / self.vertical * 8 + x / self.horizontal;
                        let offset = ((top + y) * width + left + x) * 4;
                        rgba[offset..offset + 4]
                            .copy_from_slice(&rgb(value, cb[sample], cr[sample]));
                    }
                }
            }
        }
        Ok(Image {
            width: self.width,
            height: self.height,
            rgba,
        })
    }
}

fn segment<'a>(data: &mut &'a [u8]) -> Result<&'a [u8]> {
    let length = u16::from_be_bytes([byte(data)?, byte(data)?]);
    let size = length.checked_sub(2).ok_or(Malformed)?;
    data.split_off(..size as usize).ok_or(Malformed)
}

fn byte(data: &mut &[u8]) -> Result<u8> {
    data.split_off_first().copied().ok_or(Malformed)
}

fn marker(data: &mut &[u8]) -> Result<u8> {
    if byte(data)? != 0xff {
        return Err(Malformed);
    }
    while data.first() == Some(&0xff) {
        byte(data)?;
    }
    byte(data)
}
