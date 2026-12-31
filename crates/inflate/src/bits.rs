use super::{Fault, Result};

/// Bits that arrived but are not used yet, the next one lowest.
#[derive(Clone, Copy, Default)]
pub(super) struct Bits {
    value: u64,
    count: usize,
}

impl Bits {
    /// Take whole bytes from the input while they fit.
    ///
    /// INVARIANT: At least 56 bits are here unless the input ran out. Even
    /// the longest match needs only 15 + 5 + 15 + 13 of them.
    pub(super) fn refill(&mut self, input: &mut &[u8]) {
        if self.count >= 56 {
            return;
        }
        if let Some((word, _)) = input.split_first_chunk() {
            self.value |= u64::from_le_bytes(*word) << self.count;
            let taken = (63 - self.count) / 8;
            *input = &input[taken..];
            self.count += taken * 8;
            // Keep no bits of a byte that stays in the input.
            self.value &= (1 << self.count) - 1;
            return;
        }
        while let ([byte, rest @ ..], true) = (*input, self.count < 56) {
            self.value |= u64::from(*byte) << self.count;
            self.count += 8;
            *input = rest;
        }
    }

    pub(super) fn count(&self) -> usize {
        self.count
    }

    /// The next bits without using them. Missing ones read as zero, so the
    /// caller compares the length it needs with `count`.
    pub(super) fn peek(&self) -> u64 {
        self.value
    }

    pub(super) fn skip(&mut self, count: usize) -> Result<()> {
        if count > self.count {
            return Err(Fault::NeedInput);
        }
        self.value >>= count;
        self.count -= count;
        Ok(())
    }

    pub(super) fn read(&mut self, count: usize) -> Result<usize> {
        let value = self.value & ((1 << count) - 1);
        self.skip(count)?;
        Ok(value as usize)
    }

    /// Drop the rest of a byte that is partly used.
    pub(super) fn align(&mut self) {
        let part = self.count % 8;
        self.value >>= part;
        self.count -= part;
    }
}
