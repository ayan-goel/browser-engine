use super::{Malformed, Result, byte, marker, transform::inverse};

pub(super) struct Bits<'a> {
    data: &'a [u8],
    buffered: u8,
    left: u8,
}

impl<'a> Bits<'a> {
    pub(super) fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            buffered: 0,
            left: 0,
        }
    }

    pub(super) fn bit(&mut self) -> Result<u32> {
        if self.left == 0 {
            self.buffered = byte(&mut self.data)?;
            // Within entropy data a literal FF must be followed by zero.
            // A marker here would terminate the current block prematurely.
            if self.buffered == 0xff && byte(&mut self.data)? != 0 {
                return Err(Malformed);
            }
            self.left = 8;
        }
        self.left -= 1;
        let next = self.buffered >> 7;
        self.buffered <<= 1;
        Ok(next.into())
    }

    pub(super) fn amplitude(&mut self, size: u8) -> Result<i32> {
        if size == 0 {
            return Ok(0);
        }
        let mut value = 0;
        for _ in 0..size {
            value = value * 2 + self.bit()? as i32;
        }
        // JPEG stores negative values as the complement of their magnitude.
        if value < 1 << (size - 1) {
            value -= (1 << size) - 1;
        }
        Ok(value)
    }

    pub(super) fn end_of_scan(&self) -> Result<()> {
        if self.data.is_empty() && self.buffered.leading_ones() == u32::from(self.left) {
            Ok(())
        } else {
            Err(Malformed)
        }
    }

    pub(super) fn marker(&mut self, expected: u8) -> Result<()> {
        // JPEG requires all padding bits before a marker to be set.
        if self.buffered.leading_ones() != u32::from(self.left)
            || marker(&mut self.data)? != expected
        {
            return Err(Malformed);
        }
        self.left = 0;
        self.buffered = 0;
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<()> {
        self.marker(0xd9)?;
        if !self.data.is_empty() {
            return Err(Malformed);
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub(super) struct Huffman<'a> {
    counts: &'a [u8],
    symbols: &'a [u8],
}

impl<'a> Huffman<'a> {
    pub(super) fn parse(data: &mut &'a [u8], ac: bool) -> Result<Self> {
        let counts = data.split_off(..16).ok_or(Malformed)?;
        let mut available = 1;
        let mut total = 0;
        for &count in counts {
            // Reserve the all-ones code for padding. A nonpositive count
            // of free prefixes would also permit ambiguous longer codes.
            available = available * 2 - i32::from(count);
            if available <= 0 {
                return Err(Malformed);
            }
            total += count as usize;
        }
        if !(1..=256).contains(&total) {
            return Err(Malformed);
        }
        let symbols = data.split_off(..total).ok_or(Malformed)?;
        for &symbol in symbols {
            let valid = if ac {
                (symbol & 15) <= 10
            } else {
                symbol <= 11
            };
            if !valid {
                return Err(Malformed);
            }
        }
        Ok(Self { counts, symbols })
    }

    pub(super) fn has_eob_runs(&self) -> bool {
        self.symbols
            .iter()
            .any(|&s| s & 15 == 0 && !matches!(s, 0 | 0xf0))
    }

    pub(super) fn symbol(&self, bits: &mut Bits<'_>) -> Result<u8> {
        let mut offset = 0;
        let mut code = 0;
        for &count in self.counts {
            code = code * 2 + bits.bit()?;
            if code < u32::from(count) {
                return Ok(self.symbols[offset + code as usize]);
            }
            // Only the unassigned suffix branches into longer codes.
            code -= u32::from(count);
            offset += count as usize;
        }
        Err(Malformed)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Component<'a> {
    pub quant: &'a [u8],
    pub dc: Huffman<'a>,
    pub ac: Huffman<'a>,
}

impl Component<'_> {
    pub(super) fn block(&self, bits: &mut Bits<'_>, predictor: &mut i32) -> Result<[u8; 64]> {
        let size = self.dc.symbol(bits)?;
        *predictor += bits.amplitude(size)?;
        // Reject cumulative drift beyond baseline coefficient precision
        // before dequantizing or carrying it into the next block.
        if !(-1024..=1023).contains(predictor) {
            return Err(Malformed);
        }
        let mut values = [0; 64];
        values[0] = *predictor * i32::from(self.quant[0]);
        let mut index = 1;
        while index < 64 {
            let symbol = self.ac.symbol(bits)?;
            if symbol == 0 {
                break;
            }
            // F0 skips 16 zeroes. Its last zero has size zero, so it
            // follows the same bounds check as a nonzero coefficient.
            index += (symbol >> 4) as usize;
            if index >= 64 {
                return Err(Malformed);
            }
            values[index] = bits.amplitude(symbol & 15)? * i32::from(self.quant[index]);
            index += 1;
        }
        Ok(inverse(values))
    }
}
