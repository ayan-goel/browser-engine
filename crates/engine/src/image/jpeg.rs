//! Single-scan baseline JPEG. The image store bounds the encoded input.

mod entropy;
mod header;
#[cfg(test)]
mod samples;
#[cfg(test)]
mod tests;
mod transform;

use super::{DecodeError, Expansion, Image, rgba_len};
use DecodeError::{Limit, Malformed, Unsupported};
use entropy::Bits;
use header::Scan;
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
    let (scan, data) = header::parse(bytes)?;
    let size = rgba_len(scan.width, scan.height, remaining)?;
    // Charge padded edge units and both chroma blocks even when very
    // few output pixels survive clipping. The axis limits bound the product.
    let columns = (scan.width as usize).div_ceil(8 * scan.horizontal);
    let rows = (scan.height as usize).div_ceil(8 * scan.vertical);
    let blocks = scan.horizontal * scan.vertical + if scan.chroma.is_some() { 2 } else { 0 };
    check(size, Expansion::JpegBlocks(columns * rows * blocks))?;
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(size)
        .map_err(|_| Limit("allocation"))?;
    rgba.resize(size, 0);
    scan.render(Bits::new(data), &mut rgba)?;
    Ok(Image {
        width: scan.width,
        height: scan.height,
        rgba,
    })
}

impl Scan<'_> {
    fn render(&self, mut bits: Bits<'_>, rgba: &mut [u8]) -> Result<()> {
        let width = self.width as usize;
        let height = self.height as usize;
        let mut dc = [0; 3];
        let mut units = 0;
        let mut restart = 0;

        // A minimum coded unit contains up to four luma blocks and one
        // block per chroma channel. Consume padded blocks even at the edges
        // to keep the next unit's predictors and bit position synchronized.
        for top in (0..height).step_by(8 * self.vertical) {
            for left in (0..width).step_by(8 * self.horizontal) {
                if self.interval != 0 && units == self.interval {
                    bits.marker(0xd0 + restart)?;
                    restart = (restart + 1) % 8;
                    dc = [0; 3];
                    units = 0;
                }
                units += 1;
                let mut luma = [[0; 64]; 4];
                for block in &mut luma[..self.horizontal * self.vertical] {
                    *block = self.luma.block(&mut bits, &mut dc[0])?;
                }
                let (cb, cr) = if let Some([blue, red]) = &self.chroma {
                    (
                        blue.block(&mut bits, &mut dc[1])?,
                        red.block(&mut bits, &mut dc[2])?,
                    )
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
        bits.finish()
    }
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
