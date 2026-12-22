//! RFC 1950 framing and RFC 1951 DEFLATE for one bounded PNG stream.

mod huffman;
#[cfg(test)]
mod tests;

use super::{DecodeError::Malformed, Result};
use huffman::Table;

struct Bits<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl Bits<'_> {
    fn read(&mut self, count: usize) -> Result<usize> {
        let mut value = 0;
        for shift in 0..count {
            let byte = *self.bytes.get(self.position / 8).ok_or(Malformed)?;
            let bit = (byte >> (self.position % 8)) & 1;
            value |= usize::from(bit) << shift;
            self.position += 1;
        }
        Ok(value)
    }
}

struct Output<F> {
    history: Vec<u8>,
    written: usize,
    expected: usize,
    a: u32,
    b: u32,
    emit: F,
}

impl<F: FnMut(u8) -> Result<()>> Output<F> {
    fn push(&mut self, byte: u8) -> Result<()> {
        // INVARIANT: No literal or match can grow output beyond the exact
        // filtered scanline size, even if the compressed input is tiny.
        if self.written == self.expected {
            return Err(Malformed);
        }
        (self.emit)(byte)?;
        let slot = self.written % self.history.len();
        self.history[slot] = byte;
        self.written += 1;
        self.a = (self.a + u32::from(byte)) % 65521;
        self.b = (self.b + self.a) % 65521;
        Ok(())
    }

    fn compressed(&mut self, bits: &mut Bits<'_>, trees: &(Table, Table)) -> Result<()> {
        loop {
            let symbol = trees.0.read(bits)?;
            match symbol {
                0..=255 => self.push(symbol as u8)?,
                256 => return Ok(()),
                257..=285 => {
                    let length = match_length(bits, symbol)?;
                    let code = trees.1.read(bits)?;
                    let distance = match_distance(bits, code)?;
                    if distance > self.written || distance > self.history.len() {
                        return Err(Malformed);
                    }
                    // Matches can overlap, so each new byte is immediately
                    // eligible as the source of the next byte.
                    for _ in 0..length {
                        let slot = (self.written - distance) % self.history.len();
                        self.push(self.history[slot])?;
                    }
                }
                _ => return Err(Malformed),
            }
        }
    }

    fn stored(&mut self, bits: &mut Bits<'_>) -> Result<()> {
        bits.position = bits.position.next_multiple_of(8);
        let length = bits.read(16)?;
        if length ^ bits.read(16)? != 0xffff {
            return Err(Malformed);
        }
        for _ in 0..length {
            self.push(bits.read(8)? as u8)?;
        }
        Ok(())
    }
}

fn match_length(bits: &mut Bits<'_>, symbol: usize) -> Result<usize> {
    const BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    let extra = match symbol {
        265..=284 => 1 + (symbol - 265) / 4,
        _ => 0,
    };
    Ok(BASE[symbol - 257] + bits.read(extra)?)
}

fn match_distance(bits: &mut Bits<'_>, symbol: usize) -> Result<usize> {
    match symbol {
        0..=3 => Ok(symbol + 1),
        4..=29 => {
            let extra = symbol / 2 - 1;
            let base = ((2 + symbol % 2) << extra) + 1;
            Ok(base + bits.read(extra)?)
        }
        _ => Err(Malformed),
    }
}

pub(super) fn decode(
    bytes: &[u8],
    expected: usize,
    emit: impl FnMut(u8) -> Result<()>,
) -> Result<()> {
    let [cmf, flags, ref payload @ .., a, b, c, d] = *bytes else {
        return Err(Malformed);
    };
    // PNG permits only DEFLATE without a preset dictionary. Honor even
    // small advertised windows when validating backward references.
    if cmf & 15 != 8
        || cmf >> 4 > 7
        || flags & 32 != 0
        || u16::from_be_bytes([cmf, flags]) % 31 != 0
    {
        return Err(Malformed);
    }
    let mut bits = Bits {
        bytes: payload,
        position: 0,
    };
    let mut output = Output {
        history: vec![0; 1 << (8 + (cmf >> 4))],
        written: 0,
        expected,
        a: 1,
        b: 0,
        emit,
    };
    let fixed = huffman::fixed()?;
    loop {
        let last = bits.read(1)?;
        match bits.read(2)? {
            0 => output.stored(&mut bits)?,
            1 => output.compressed(&mut bits, &fixed)?,
            2 => {
                let trees = huffman::dynamic(&mut bits)?;
                output.compressed(&mut bits, &trees)?;
            }
            _ => return Err(Malformed),
        }
        if last == 1 {
            break;
        }
    }

    let checksum = (output.b << 16) | output.a;
    if bits.position.div_ceil(8) != payload.len()
        || output.written != expected
        || checksum != u32::from_be_bytes([a, b, c, d])
    {
        return Err(Malformed);
    }
    Ok(())
}
