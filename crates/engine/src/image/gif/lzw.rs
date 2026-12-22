use super::{Malformed, Result, block, byte};

// GIF caps codes at 12 bits. Prefix links and a reversed phrase occupy
// 16 KiB total, independent of the compressed and uncompressed lengths.
const CAPACITY: usize = 1 << 12;

pub(super) fn decode(mut bytes: &[u8], mut emit: impl FnMut(u8) -> Result<()>) -> Result<()> {
    let minimum = byte(&mut bytes)?;
    if !(2..=8).contains(&minimum) {
        return Err(Malformed);
    }
    let clear = 1usize << minimum;
    let end = clear + 1;
    let mut bits = Codes {
        bytes,
        data: &[],
        pending: 0,
        available: 0,
    };
    let mut prefix = [0u16; CAPACITY];
    let mut suffix = [0u8; CAPACITY];
    let mut phrase = [0u8; CAPACITY];
    let mut next = end + 1;
    let mut width = minimum + 1;
    let mut previous = None;

    loop {
        let code = bits.read(width)?;
        if code == end {
            return bits.finish();
        }
        if code == clear {
            // Stale links are unreachable because only entries below next
            // may be followed. Clearing the arrays on each reset would let
            // a run of clear codes multiply work without producing pixels.
            next = end + 1;
            width = minimum + 1;
            previous = None;
            continue;
        }
        if code > next {
            return Err(Malformed);
        }
        // Only the next free code can refer to an unfinished entry. Its
        // expansion is the previous phrase followed by its own first byte.
        let mut link = if code == next {
            previous.ok_or(Malformed)?
        } else {
            code
        };
        let mut count = 0;
        while link > end {
            // INVARIANT: Each entry points to an earlier initialized code.
            // Links strictly decrease, bounding the walk by the table size.
            phrase[count] = suffix[link];
            count += 1;
            link = usize::from(prefix[link]);
        }
        let first = link as u8;
        emit(first)?;
        for &value in phrase[..count].iter().rev() {
            emit(value)?;
        }
        if code == next {
            emit(first)?;
        }
        if let Some(prior) = previous {
            // A full table stays frozen until the encoder sends a clear.
            // Growing any further would consume a bit of the following code.
            if next < CAPACITY {
                prefix[next] = prior as u16;
                suffix[next] = first;
                next += 1;
                if next == 1 << width && width < 12 {
                    width += 1;
                }
            }
        }
        previous = Some(code);
    }
}

struct Codes<'a> {
    bytes: &'a [u8],
    data: &'a [u8],
    pending: u32,
    available: u8,
}

impl Codes<'_> {
    fn read(&mut self, width: u8) -> Result<usize> {
        // Codes run least-significant bit first across sub-block boundaries.
        // A zero-length block before the end code is a truncated stream.
        while self.available < width {
            if self.data.is_empty() {
                self.data = block(&mut self.bytes)?;
            }
            self.pending |= u32::from(byte(&mut self.data)?) << self.available;
            self.available += 8;
        }
        let code = self.pending & ((1 << width) - 1);
        self.pending >>= width;
        self.available -= width;
        Ok(code as usize)
    }

    fn finish(self) -> Result<()> {
        // Only padding bits may follow the end code. Require a terminator
        // and a trailer or next block marker without parsing later frames.
        if self.data.is_empty() && matches!(self.bytes, [0, 0x3b | 0x21 | 0x2c, ..]) {
            Ok(())
        } else {
            Err(Malformed)
        }
    }
}
