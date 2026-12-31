use super::{
    Fault, Malformed, Result,
    bits::Bits,
    dynamic::Dynamic,
    huffman::{self, Table},
    matches::{match_distance, match_length},
    window::Window,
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

/// Why the blocks stopped.
pub(super) enum Stop {
    /// Every token that the input completes is in the window.
    Input,
    /// The caller has to take what the window holds.
    Output,
    /// The last block ended.
    End,
}

impl Blocks {
    /// INVARIANT: Only complete tokens consume bits. Each step works on a
    /// copy and commits it, so a stream can be cut between any two bytes.
    pub(super) fn run(&mut self, input: &mut &[u8], window: &mut Window) -> Result<Stop> {
        loop {
            if !window.ready() {
                return Ok(Stop::Output);
            }
            self.bits.refill(input);
            let step = match self.phase {
                Phase::Fixed => {
                    let trees = self.fixed.as_ref().ok_or(Malformed)?;
                    symbols(&mut self.bits, trees, input, window)
                }
                Phase::Compressed => {
                    let trees = self.trees.as_ref().ok_or(Malformed)?;
                    symbols(&mut self.bits, trees, input, window)
                }
                Phase::Stored(remaining) if remaining > 0 => self.stored(remaining, input, window),
                _ => {
                    let mut bits = self.bits;
                    let step = self.header(&mut bits);
                    if step.is_ok() {
                        self.bits = bits;
                    }
                    step
                }
            };
            match step {
                Ok(false) => {}
                Ok(true) => {
                    self.phase = Phase::Header;
                    if self.last {
                        return Ok(Stop::End);
                    }
                }
                Err(Fault::NeedInput) if input.is_empty() => return Ok(Stop::Input),
                Err(Fault::NeedInput) => {}
                Err(Malformed) => return Err(Malformed),
            }
        }
    }

    /// One whole byte that arrived together with the end of the last block.
    pub(super) fn leftover(&mut self) -> Option<u8> {
        self.bits.align();
        self.bits.read(8).ok().map(|byte| byte as u8)
    }

    /// One step outside compressed data. True ends the block.
    fn header(&mut self, bits: &mut Bits) -> Result<bool> {
        match self.phase {
            Phase::Header => {
                let last = bits.read(1)? == 1;
                self.phase = match bits.read(2)? {
                    0 => {
                        bits.align();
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
                Ok(false)
            }
            Phase::Lengths => {
                let header = self.dynamic.as_mut().ok_or(Malformed)?;
                if let Some(trees) = header.advance(bits)? {
                    self.trees = Some(trees);
                    self.phase = Phase::Compressed;
                }
                Ok(false)
            }
            _ => Ok(true),
        }
    }

    fn stored(
        &mut self,
        mut remaining: usize,
        input: &mut &[u8],
        window: &mut Window,
    ) -> Result<bool> {
        // Bytes that were taken ahead come first.
        while remaining > 0
            && window.ready()
            && let Ok(byte) = self.bits.read(8)
        {
            window.literal(byte as u8);
            remaining -= 1;
        }
        if self.bits.count() == 0 {
            let count = window.stored(&input[..input.len().min(remaining)]);
            *input = &input[count..];
            remaining -= count;
        }
        self.phase = Phase::Stored(remaining);
        if remaining > 0 && window.ready() {
            return Err(Fault::NeedInput);
        }
        Ok(false)
    }
}

/// Decode until the block ends or either side has to wait.
fn symbols(
    bits: &mut Bits,
    (literals, distances): &(Table, Table),
    input: &mut &[u8],
    window: &mut Window,
) -> Result<bool> {
    while window.ready() {
        bits.refill(input);
        let mut next = *bits;
        let symbol = literals.read(&mut next)?;
        match symbol {
            0..=255 => window.literal(symbol as u8),
            256 => {
                *bits = next;
                return Ok(true);
            }
            257..=285 => {
                let length = match_length(&mut next, symbol)?;
                let code = distances.read(&mut next)?;
                let distance = match_distance(&mut next, code)?;
                window.copy(length, distance).map_err(|_| Malformed)?;
            }
            _ => return Err(Malformed),
        }
        *bits = next;
    }
    Ok(false)
}
