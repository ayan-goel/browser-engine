//! The document store decodes only the first image. Explicit offline
//! selection shares the same descriptor, palette and pixel checks.

#[cfg(test)]
mod code_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod frame_tests;
mod lzw;
#[cfg(not(target_arch = "wasm32"))]
pub(super) mod sequence;
#[cfg(test)]
mod tests;

use super::{DecodeError, Expansion, Image, rgba_len};
use DecodeError::{Limit, Malformed};

type Result<T> = std::result::Result<T, DecodeError>;

pub(super) const SIGNATURES: [&[u8]; 2] = [b"GIF87a", b"GIF89a"];

#[cfg(test)]
fn decode(bytes: &[u8], remaining: usize) -> Result<Image> {
    decode_with(bytes, remaining, |_, _| Ok(()))
}

pub(super) fn decode_with(
    mut bytes: &[u8],
    remaining: usize,
    check: impl FnOnce(usize, Expansion) -> Result<()>,
) -> Result<Image> {
    let (screen, _) = Screen::read(&mut bytes, remaining)?;
    let transparent = first_image(&mut bytes)?;
    let frame = screen.frame(&mut bytes, transparent)?;
    check(screen.size, Expansion::GifIndices(frame.indices()))?;
    let mut image = screen.blank()?;
    frame.paint(&mut image)?;
    Ok(image)
}

struct Screen<'a> {
    width: u32,
    height: u32,
    size: usize,
    global: Option<&'a [[u8; 3]]>,
}

impl<'a> Screen<'a> {
    fn read(bytes: &mut &'a [u8], remaining: usize) -> Result<(Self, u8)> {
        if !matches!(take(bytes, 6)?, b"GIF87a" | b"GIF89a") {
            return Err(Malformed);
        }
        let width = dimension(bytes)?;
        let height = dimension(bytes)?;
        // INVARIANT: Charge the full logical screen, even for a one-pixel frame.
        let size = rgba_len(width, height, remaining)?;
        let fields = take(bytes, 3)?;
        let global = palette(bytes, fields[0])?;
        Ok((
            Self {
                width,
                height,
                size,
                global,
            },
            fields[1],
        ))
    }

    fn blank(&self) -> Result<Image> {
        let mut rgba = Vec::new();
        rgba.try_reserve_exact(self.size)
            .map_err(|_| Limit("allocation"))?;
        // Uncovered pixels reveal the page even with a global palette.
        rgba.resize(self.size, 0);
        Ok(Image {
            width: self.width,
            height: self.height,
            rgba,
        })
    }

    fn frame(&self, bytes: &mut &'a [u8], transparent: Option<u8>) -> Result<Frame<'a>> {
        let left = dimension(bytes)?;
        let top = dimension(bytes)?;
        let columns = dimension(bytes)?;
        let rows = dimension(bytes)?;
        // Each operand came from a 16-bit field. Check the sums in u32 before
        // constructing any destination indices, including transparent pixels.
        if columns == 0 || rows == 0 || left + columns > self.width || top + rows > self.height {
            return Err(Malformed);
        }
        let flags = byte(bytes)?;
        let colors = palette(bytes, flags)?.or(self.global).ok_or(Malformed)?;
        if transparent.is_some_and(|i| usize::from(i) >= colors.len()) {
            return Err(Malformed);
        }
        Ok(Frame {
            left,
            top,
            columns,
            rows,
            flags,
            colors,
            transparent,
            data: bytes,
        })
    }
}

struct Frame<'a> {
    left: u32,
    top: u32,
    columns: u32,
    rows: u32,
    flags: u8,
    colors: &'a [[u8; 3]],
    transparent: Option<u8>,
    data: &'a [u8],
}

impl Frame<'_> {
    fn indices(&self) -> usize {
        (self.columns * self.rows) as usize
    }

    fn paint(&self, image: &mut Image) -> Result<()> {
        self.expand(image.width, |offset, color| {
            image.rgba[offset..offset + 4].copy_from_slice(&color);
        })
    }

    fn expand(&self, width: u32, mut emit: impl FnMut(usize, [u8; 4])) -> Result<()> {
        let mut positions = row_order(self.rows, self.flags & 0x40 != 0).flat_map(|row| {
            let start = (self.top + row) * width + self.left;
            start..start + self.columns
        });
        lzw::decode(self.data, |index| {
            let offset = positions.next().ok_or(Malformed)? as usize * 4;
            let &[r, g, b] = self.colors.get(usize::from(index)).ok_or(Malformed)?;
            if Some(index) != self.transparent {
                emit(offset, [r, g, b, 255]);
            }
            Ok(())
        })?;
        if positions.next().is_some() {
            return Err(Malformed);
        }
        Ok(())
    }
}

fn row_order(rows: u32, interlaced: bool) -> impl Iterator<Item = u32> {
    // Empty passes vanish naturally for short images. Streaming the four
    // passes avoids a frame-sized index buffer or a second pixel copy.
    let passes: &[(u32, usize)] = if interlaced {
        &[(0, 8), (4, 8), (2, 4), (1, 2)]
    } else {
        &[(0, 1)]
    };
    passes
        .iter()
        .flat_map(move |&(start, step)| (start..rows).step_by(step))
}

fn first_image(bytes: &mut &[u8]) -> Result<Option<u8>> {
    let mut transparent = None;
    loop {
        match byte(bytes)? {
            0x2c => return Ok(transparent),
            0x21 => (),
            _ => return Err(Malformed),
        }
        match byte(bytes)? {
            0xf9 => {
                let [flags, _, _, index] = block(bytes)? else {
                    return Err(Malformed);
                };
                transparent = (flags & 1 != 0).then_some(*index);
                if byte(bytes)? != 0 {
                    return Err(Malformed);
                }
                continue;
            }
            0x01 => {
                // Plain text consumes graphic control even though we skip
                // rendering it. Comments and application data do not.
                if block(bytes)?.len() != 12 {
                    return Err(Malformed);
                }
                transparent = None;
            }
            0xff => {
                if block(bytes)?.len() != 11 {
                    return Err(Malformed);
                }
            }
            _ => (),
        }
        while !block(bytes)?.is_empty() {}
    }
}

fn palette<'a>(bytes: &mut &'a [u8], flags: u8) -> Result<Option<&'a [[u8; 3]]>> {
    if flags & 0x80 == 0 {
        return Ok(None);
    }
    let entries = 2usize << (flags & 7);
    Ok(Some(take(bytes, entries * 3)?.as_chunks::<3>().0))
}

fn dimension(bytes: &mut &[u8]) -> Result<u32> {
    let pair = take(bytes, 2)?.try_into().map_err(|_| Malformed)?;
    Ok(u16::from_le_bytes(pair).into())
}

fn block<'a>(bytes: &mut &'a [u8]) -> Result<&'a [u8]> {
    let length = byte(bytes)?;
    take(bytes, usize::from(length))
}

fn byte(bytes: &mut &[u8]) -> Result<u8> {
    bytes.split_off_first().copied().ok_or(Malformed)
}

fn take<'a>(bytes: &mut &'a [u8], size: usize) -> Result<&'a [u8]> {
    bytes.split_off(..size).ok_or(Malformed)
}
