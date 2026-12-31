use super::{Fault, Malformed, Result, bits::Bits};

/// Canonical codes with a direct table for the short, common ones.
pub(super) struct Table {
    counts: [usize; 16],
    symbols: [u16; 288],
    /// By the next bits as they arrive: the symbol and, in the low four
    /// bits, its length. Zero sends a longer code to the counts above.
    fast: Vec<u16>,
}

impl Table {
    /// `width` bits index the direct table.
    pub(super) fn build(lengths: &[u8], require_complete: bool, width: usize) -> Result<Self> {
        let mut counts = [0_usize; 16];
        for &length in lengths {
            if length != 0 {
                counts[usize::from(length)] += 1;
            }
        }

        // Every deeper level doubles the remaining prefix space. Reject
        // oversubscription, and permit only DEFLATE's degenerate data trees.
        let mut free = 1_usize;
        let mut offsets = [0; 16];
        let mut codes = [0_usize; 16];
        for depth in 1..16 {
            free = (free * 2).checked_sub(counts[depth]).ok_or(Malformed)?;
            offsets[depth] = offsets[depth - 1] + counts[depth - 1];
            codes[depth] = (codes[depth - 1] + counts[depth - 1]) * 2;
        }
        let single = counts[1] == 1 && counts[2..].iter().all(|&count| count == 0);
        let degenerate = !require_complete && (lengths == [0] || single);
        if free != 0 && !degenerate {
            return Err(Malformed);
        }

        let mut symbols = [0; 288];
        let mut fast = vec![0; 1 << width];
        for (symbol, &length) in lengths.iter().enumerate() {
            let depth = usize::from(length);
            if depth == 0 {
                continue;
            }
            symbols[offsets[depth]] = symbol as u16;
            offsets[depth] += 1;
            let code = codes[depth];
            codes[depth] += 1;
            if depth <= width {
                // Codes arrive most significant bit first, while scalar
                // fields and this index use the other order.
                let first = (code as u32).reverse_bits() as usize >> (32 - depth);
                let entry = (symbol as u16) << 4 | u16::from(length);
                for slot in fast[first..].iter_mut().step_by(1 << depth) {
                    *slot = entry;
                }
            }
        }
        Ok(Self {
            counts,
            symbols,
            fast,
        })
    }

    pub(super) fn read(&self, bits: &mut Bits) -> Result<usize> {
        let next = bits.peek();
        let entry = self.fast[next as usize & (self.fast.len() - 1)];
        if entry != 0 {
            bits.skip(usize::from(entry & 15))?;
            return Ok(usize::from(entry >> 4));
        }
        self.search(next, bits)
    }

    #[cold]
    fn search(&self, next: u64, bits: &mut Bits) -> Result<usize> {
        let mut offset = 0;
        let mut code = 0;
        for (depth, &count) in self.counts.iter().enumerate().skip(1) {
            // Never judge a code by bits that have not arrived.
            if depth > bits.count() {
                return Err(Fault::NeedInput);
            }
            code = code * 2 + (next >> (depth - 1) & 1) as usize;
            if code < count {
                bits.skip(depth)?;
                return Ok(usize::from(self.symbols[offset + code]));
            }
            code -= count;
            offset += count;
        }
        Err(Malformed)
    }
}

pub(super) const LITERALS: usize = 10;
pub(super) const DISTANCES: usize = 8;

pub(super) fn fixed() -> Result<(Table, Table)> {
    let mut lengths = [8; 288];
    lengths[144..256].fill(9);
    lengths[256..280].fill(7);
    Ok((
        Table::build(&lengths, true, LITERALS)?,
        Table::build(&[5; 32], true, DISTANCES)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::{Bits, Table};

    #[test]
    fn incomplete_and_oversubscribed_codes_are_rejected() {
        for lengths in [&[1, 1, 1][..], &[2, 2], &[1, 2], &[0, 0]] {
            assert!(Table::build(lengths, false, 8).is_err());
        }
        // A single distance code can use one bit or be absent for literal-only
        // blocks. The code length alphabet must still be complete.
        for lengths in [&[0][..], &[0, 1]] {
            assert!(Table::build(lengths, false, 8).is_ok());
            assert!(Table::build(lengths, true, 8).is_err());
        }
    }

    #[test]
    fn direct_and_searched_codes_agree_at_every_length() {
        // One code of each length up to 15 and a second one of the longest.
        let mut lengths: Vec<u8> = (1..=15).collect();
        lengths.push(15);
        for symbol in 0..lengths.len() {
            let depth = usize::from(lengths[symbol]);
            let code = if symbol == 15 {
                (1u32 << 15) - 1
            } else {
                (1 << depth) - 2
            };
            let word = u64::from(code.reverse_bits() >> (32 - depth)) | 0b101 << depth;
            for width in [1, 7, 8, 10] {
                let table = Table::build(&lengths, true, width).unwrap();
                let mut bits = Bits::default();
                bits.refill(&mut &word.to_le_bytes()[..]);
                assert_eq!(table.read(&mut bits).ok(), Some(symbol));
                assert_eq!(bits.read(3).ok(), Some(0b101), "{depth} {width}");
            }
        }
    }
}
