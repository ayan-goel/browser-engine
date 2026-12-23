use super::{Bits, Huffman, Malformed, Result};

pub(super) fn decode(
    bits: &mut Bits<'_>,
    table: Huffman<'_>,
    mut band: &mut [i16],
    low: u8,
    refine: bool,
    run: &mut usize,
) -> Result<()> {
    let step = 1 << low;
    while *run == 0 && !band.is_empty() {
        let symbol = table.symbol(bits)?;
        let zeros = symbol >> 4;
        let size = symbol & 15;
        if size == 0 && zeros < 15 {
            // This block is the first of 2^r plus r unsigned extra bits.
            *run = 1;
            for _ in 0..zeros {
                *run = *run * 2 + bits.bit()? as usize;
            }
            break;
        }
        // New AC magnitudes must fit ten bits after shifting. A refinement
        // inserts only a sign bit and reads it before any correction bits.
        if size != 0 && (size + low > 10 || (refine && size != 1)) {
            return Err(Malformed);
        }
        let value = (bits.amplitude(size)? as i16) * step;
        // F0 names the sixteenth zero and leaves it zero. Existing values
        // consume correction bits but never count toward the zero run.
        for skipped in 0..=zeros {
            loop {
                let slot = band.split_off_first_mut().ok_or(Malformed)?;
                if *slot == 0 {
                    if skipped == zeros {
                        *slot = value;
                    }
                    break;
                }
                correct(bits, slot, step)?;
            }
        }
    }
    if *run != 0 {
        *run -= 1;
        if refine {
            for value in band {
                if *value != 0 {
                    correct(bits, value, step)?;
                }
            }
        }
    }
    Ok(())
}

fn correct(bits: &mut Bits<'_>, value: &mut i16, step: i16) -> Result<()> {
    // The validated progression visits this bit once. A set bit moves
    // the magnitude away from zero without changing its sign.
    if bits.bit()? != 0 {
        *value += value.signum() * step;
    }
    Ok(())
}
