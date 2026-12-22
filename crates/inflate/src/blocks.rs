use super::{
    Bits, Fault, Malformed, Result,
    dynamic::Dynamic,
    huffman::{self, Table},
    matches::{match_distance, match_length},
};

#[derive(Default)]
pub(super) struct Blocks {
    bits: Bits,
    phase: Phase,
    last: bool,
    fixed: Option<(Table, Table)>,
    trees: Option<(Table, Table)>,
    dynamic: Option<Dynamic>,
}

#[derive(Default)]
enum Phase {
    #[default]
    Header,
    Stored(usize),
    Lengths,
    Fixed,
    Compressed,
}

pub(super) enum Token {
    Continue,
    Literal(u8),
    Copy { length: usize, distance: usize },
    End,
}

impl Blocks {
    // INVARIANT: Only complete tokens consume bits. Even the longest match
    // needs at most 15 + 5 + 15 + 13 bits, so one more byte fits in u64.
    pub(super) fn feed(&mut self, byte: u8) {
        self.bits.value |= u64::from(byte) << self.bits.count;
        self.bits.count += 8;
    }

    pub(super) fn next(&mut self) -> Result<Token> {
        let mut bits = self.bits;
        let token = self.read(&mut bits)?;
        self.bits = bits;
        Ok(token)
    }

    fn read(&mut self, bits: &mut Bits) -> Result<Token> {
        match self.phase {
            Phase::Header => {
                let last = bits.read(1)? == 1;
                self.phase = match bits.read(2)? {
                    0 => {
                        bits.read(bits.count % 8)?;
                        let length = bits.read(16)?;
                        if length ^ bits.read(16)? != 0xffff {
                            return Err(Malformed);
                        }
                        Phase::Stored(length)
                    }
                    1 => {
                        if self.fixed.is_none() {
                            self.fixed = Some(huffman::fixed()?);
                        }
                        Phase::Fixed
                    }
                    2 => {
                        self.dynamic = Some(Dynamic::start(bits)?);
                        Phase::Lengths
                    }
                    _ => return Err(Malformed),
                };
                self.last = last;
                Ok(Token::Continue)
            }
            Phase::Lengths => {
                let header = self.dynamic.as_mut().ok_or(Malformed)?;
                if let Some(trees) = header.advance(bits)? {
                    self.trees = Some(trees);
                    self.phase = Phase::Compressed;
                }
                Ok(Token::Continue)
            }
            Phase::Stored(0) => Ok(self.end_block()),
            Phase::Stored(remaining) => {
                let byte = bits.read(8)? as u8;
                self.phase = Phase::Stored(remaining - 1);
                Ok(Token::Literal(byte))
            }
            Phase::Fixed | Phase::Compressed => {
                let trees = if matches!(self.phase, Phase::Fixed) {
                    &self.fixed
                } else {
                    &self.trees
                }
                .as_ref()
                .ok_or(Malformed)?;
                let symbol = trees.0.read(bits)?;
                match symbol {
                    0..=255 => Ok(Token::Literal(symbol as u8)),
                    256 => Ok(self.end_block()),
                    257..=285 => {
                        let length = match_length(bits, symbol)?;
                        let code = trees.1.read(bits)?;
                        let distance = match_distance(bits, code)?;
                        Ok(Token::Copy { length, distance })
                    }
                    _ => Err(Malformed),
                }
            }
        }
    }

    fn end_block(&mut self) -> Token {
        self.phase = Phase::Header;
        if self.last {
            Token::End
        } else {
            Token::Continue
        }
    }
}

impl Bits {
    pub(super) fn read(&mut self, count: usize) -> Result<usize> {
        if count > self.count {
            return Err(Fault::NeedInput);
        }
        let value = self.value & ((1 << count) - 1);
        self.value >>= count;
        self.count -= count;
        Ok(value as usize)
    }
}
