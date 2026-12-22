use super::{Bits, Malformed, Result};

pub(super) struct Table {
    counts: [usize; 16],
    symbols: [u16; 288],
}

impl Table {
    pub(super) fn build(lengths: &[u8], require_complete: bool) -> Result<Self> {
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
        for depth in 1..16 {
            free = (free * 2).checked_sub(counts[depth]).ok_or(Malformed)?;
            offsets[depth] = offsets[depth - 1] + counts[depth - 1];
        }
        let single = counts[1] == 1 && counts[2..].iter().all(|&count| count == 0);
        let degenerate = !require_complete && (lengths == [0] || single);
        if free != 0 && !degenerate {
            return Err(Malformed);
        }

        let mut symbols = [0; 288];
        for (symbol, &length) in lengths.iter().enumerate() {
            if length != 0 {
                let slot = &mut offsets[usize::from(length)];
                symbols[*slot] = symbol as u16;
                *slot += 1;
            }
        }
        Ok(Self { counts, symbols })
    }

    pub(super) fn read(&self, bits: &mut Bits) -> Result<usize> {
        // Canonical codes are consecutive at each depth, transmitted most
        // significant bit first even though scalar fields use the other order.
        let mut offset = 0;
        let mut code = 0;
        for &count in &self.counts[1..] {
            code = code * 2 + bits.read(1)?;
            if code < count {
                return Ok(usize::from(self.symbols[offset + code]));
            }
            code -= count;
            offset += count;
        }
        Err(Malformed)
    }
}

pub(super) fn fixed() -> Result<(Table, Table)> {
    let mut lengths = [8; 288];
    lengths[144..256].fill(9);
    lengths[256..280].fill(7);
    Ok((Table::build(&lengths, true)?, Table::build(&[5; 32], true)?))
}

#[cfg(test)]
mod tests {
    use super::Table;

    #[test]
    fn incomplete_and_oversubscribed_codes_are_rejected() {
        for lengths in [&[1, 1, 1][..], &[2, 2], &[1, 2], &[0, 0]] {
            assert!(Table::build(lengths, false).is_err());
        }
        // A single distance code can use one bit or be absent for literal-only
        // blocks. The code length alphabet must still be complete.
        for lengths in [&[0][..], &[0, 1]] {
            assert!(Table::build(lengths, false).is_ok());
            assert!(Table::build(lengths, true).is_err());
        }
    }
}
