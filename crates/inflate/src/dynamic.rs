use super::{
    Malformed, Result,
    bits::Bits,
    huffman::{DISTANCES, LITERALS, Table},
};

const ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

pub(super) struct Dynamic {
    literals: usize,
    total: usize,
    codes: usize,
    lengths: [u8; 286 + 32],
    pos: usize,
    alphabet: Option<Table>,
}

impl Dynamic {
    pub(super) fn start(bits: &mut Bits) -> Result<Self> {
        let literals = bits.read(5)? + 257;
        let distances = bits.read(5)? + 1;
        let codes = bits.read(4)? + 4;
        if literals > 286 {
            return Err(Malformed);
        }
        Ok(Self {
            literals,
            total: literals + distances,
            codes,
            lengths: [0; 286 + 32],
            pos: 0,
            alphabet: None,
        })
    }

    // Commit one complete length or repeat at a time. A fragmented input
    // never causes a previously parsed alphabet or prefix to be rebuilt.
    pub(super) fn advance(&mut self, bits: &mut Bits) -> Result<Option<(Table, Table)>> {
        let Some(alphabet) = &self.alphabet else {
            self.lengths[ORDER[self.pos]] = bits.read(3)? as u8;
            self.pos += 1;
            if self.pos == self.codes {
                self.alphabet = Some(Table::build(&self.lengths[..19], true, 7)?);
                self.pos = 0;
            }
            return Ok(None);
        };

        let (length, count) = match alphabet.read(bits)? {
            value @ 0..=15 => (value as u8, 1),
            16 if self.pos > 0 => (self.lengths[self.pos - 1], bits.read(2)? + 3),
            17 => (0, bits.read(3)? + 3),
            18 => (0, bits.read(7)? + 11),
            _ => return Err(Malformed),
        };
        // A repeat may cross the literal/distance boundary, never the total.
        if self.pos + count > self.total {
            return Err(Malformed);
        }
        self.lengths[self.pos..self.pos + count].fill(length);
        self.pos += count;
        if self.pos < self.total {
            return Ok(None);
        }
        if self.lengths[256] == 0 {
            return Err(Malformed);
        }
        Ok(Some((
            Table::build(&self.lengths[..self.literals], false, LITERALS)?,
            Table::build(&self.lengths[self.literals..self.total], false, DISTANCES)?,
        )))
    }
}
