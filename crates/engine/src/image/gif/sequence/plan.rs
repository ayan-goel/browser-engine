use super::{Limit, Result, Screen, Sequence, Step};
use crate::image::gif::{block, byte};
use crate::image::{
    DecodeError::{Malformed, Unsupported},
    MAX_LIVE, MAX_PIXELS,
};

const MAX_FRAMES: usize = 256;

#[derive(Default)]
struct Control {
    delay: u16,
    disposal: u8,
    transparent: Option<u8>,
}

pub(super) fn read(mut bytes: &[u8]) -> Result<Sequence<'_>> {
    let (screen, index) = Screen::read(&mut bytes, MAX_LIVE)?;
    let background = if let Some(colors) = screen.global {
        let &[r, g, b] = colors.get(usize::from(index)).ok_or(Malformed)?;
        [r, g, b, 255]
    } else {
        [0; 4]
    };
    let mut steps = Vec::new();
    let mut repeats = None;
    let mut control: Option<Control> = None;
    let mut until = 0u64;
    let mut remaining = MAX_PIXELS;
    loop {
        match byte(&mut bytes)? {
            b';' if !steps.is_empty() && control.is_none() && bytes.is_empty() => break,
            b'!' => match byte(&mut bytes)? {
                0xf9 if control.is_none() => control = Some(graphic_control(&mut bytes)?),
                0xf9 => return Err(Malformed),
                0xfe => skip_blocks(&mut bytes)?,
                0xff => application(&mut bytes, steps.is_empty(), &mut repeats)?,
                // Plain text is another graphic. Skipping it would lose
                // control scope, timing and the pixels restored afterwards.
                _ => return Err(Unsupported),
            },
            b',' => {
                // Tiny rectangles still initialize a full LZW dictionary.
                // Bound that fixed cost separately from their total area.
                if steps.len() == MAX_FRAMES {
                    return Err(Limit("GIF frames"));
                }
                let control = control.take().unwrap_or_default();
                let frame = screen.frame(&mut bytes, control.transparent)?;
                if frame.flags & 0x18 != 0 {
                    return Err(Malformed);
                }
                remaining = remaining
                    .checked_sub(frame.indices())
                    .ok_or(Limit("GIF indices"))?;
                // Even zero-delay frames get one explicit tick. With 256
                // frames of at most 65535 ticks the sum always fits u64.
                until += u64::from(control.delay.max(1));
                steps.try_reserve(1).map_err(|_| Limit("allocation"))?;
                steps.push(Step {
                    frame,
                    disposal: control.disposal,
                    until,
                });
                byte(&mut bytes)?;
                skip_blocks(&mut bytes)?;
            }
            _ => return Err(Malformed),
        }
    }
    Ok(Sequence {
        screen,
        background,
        steps,
        repeats,
    })
}

fn skip_blocks(bytes: &mut &[u8]) -> Result<()> {
    while !block(bytes)?.is_empty() {}
    Ok(())
}

fn graphic_control(bytes: &mut &[u8]) -> Result<Control> {
    let &[flags, lo, hi, index] = block(bytes)? else {
        return Err(Malformed);
    };
    if flags & 0xf0 != 0 || byte(bytes)? != 0 {
        return Err(Malformed);
    }
    if flags & 2 != 0 {
        return Err(Unsupported);
    }
    Ok(Control {
        delay: u16::from_le_bytes([lo, hi]),
        disposal: flags >> 2,
        transparent: (flags & 1 != 0).then_some(index),
    })
}

fn application(bytes: &mut &[u8], before_images: bool, repeats: &mut Option<u16>) -> Result<()> {
    let name = block(bytes)?;
    if name.len() != 11 {
        return Err(Malformed);
    }
    if !matches!(name, b"NETSCAPE2.0" | b"ANIMEXTS1.0") {
        return skip_blocks(bytes);
    }
    let &[1, lo, hi] = block(bytes)? else {
        return Err(Malformed);
    };
    if !before_images || repeats.is_some() || byte(bytes)? != 0 {
        return Err(Malformed);
    }
    *repeats = Some(u16::from_le_bytes([lo, hi]));
    Ok(())
}
