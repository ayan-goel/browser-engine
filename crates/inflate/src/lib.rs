//! Incremental, I/O-free RFC 1950, 1951 and 1952 decoding.
#![forbid(unsafe_code)]

mod blocks;
mod checksum;
mod dynamic;
mod gzip;
mod huffman;
mod matches;

use Fault::Malformed;
use blocks::{Blocks, Token};
use checksum::Checksum;
pub use checksum::Crc32;

#[derive(Clone, Copy, Default)]
struct Bits {
    value: u64,
    count: usize,
}

enum Fault {
    NeedInput,
    Malformed,
}

type Result<T, E = Fault> = std::result::Result<T, E>;

#[derive(Debug, Eq, PartialEq)]
pub struct Invalid;

/// One stream. The owner bounds input and must charge each emitted byte
/// before buffering it. Keep all output private until finish succeeds.
pub struct Decoder {
    phase: Phase,
    blocks: Blocks,
    history: Vec<u8>,
    written: usize,
    checksum: Checksum,
}

enum Phase {
    Zlib,
    Gzip(gzip::Header),
    Flags(u8),
    Deflate,
    Trailer([u8; 8], usize),
    Complete,
    Failed,
}

impl Decoder {
    pub fn zlib() -> Self {
        Self::new(Phase::Zlib, Checksum::Adler { a: 1, b: 0 })
    }

    pub fn gzip() -> Self {
        Self::new(
            Phase::Gzip(gzip::Header::default()),
            Checksum::Crc(Crc32::default()),
        )
    }

    fn new(phase: Phase, checksum: Checksum) -> Self {
        Self {
            phase,
            blocks: Blocks::default(),
            history: Vec::new(),
            written: 0,
            checksum,
        }
    }

    /// Any failure, including rejection by the sink, permanently retires
    /// this decoder. Drop it between reads to cancel without further output.
    pub fn push<E: From<Invalid>>(
        &mut self,
        bytes: &[u8],
        mut emit: impl FnMut(u8) -> Result<(), E>,
    ) -> Result<(), E> {
        if matches!(self.phase, Phase::Failed) {
            return Err(Invalid.into());
        }
        for &byte in bytes {
            if let Err(error) = self.consume(byte, &mut emit) {
                self.phase = Phase::Failed;
                return Err(error);
            }
        }
        Ok(())
    }

    pub fn finish(self) -> Result<(), Invalid> {
        match self.phase {
            Phase::Complete => Ok(()),
            _ => Err(Invalid),
        }
    }

    fn consume<E: From<Invalid>>(
        &mut self,
        byte: u8,
        emit: &mut impl FnMut(u8) -> Result<(), E>,
    ) -> Result<(), E> {
        match &mut self.phase {
            Phase::Zlib => self.phase = Phase::Flags(byte),
            Phase::Gzip(header) => {
                if header.push(byte)? {
                    self.history.resize(32 * 1024, 0);
                    self.phase = Phase::Deflate;
                }
            }
            Phase::Flags(cmf) => {
                // No preset dictionary. Honor even small advertised windows
                // when validating backward references.
                if *cmf & 15 != 8
                    || *cmf >> 4 > 7
                    || byte & 32 != 0
                    || !u16::from_be_bytes([*cmf, byte]).is_multiple_of(31)
                {
                    return Err(Invalid.into());
                }
                self.history.resize(1 << (8 + (*cmf >> 4)), 0);
                self.phase = Phase::Deflate;
            }
            Phase::Deflate => {
                self.blocks.feed(byte);
                loop {
                    match self.blocks.next() {
                        Err(Fault::NeedInput) => break,
                        Err(Malformed) => return Err(Invalid.into()),
                        Ok(Token::Continue) => (),
                        Ok(Token::Literal(b)) => self.output(b, emit)?,
                        Ok(Token::Copy { length, distance }) => {
                            if distance > self.written || distance > self.history.len() {
                                return Err(Invalid.into());
                            }
                            // Matches can overlap, making each new byte
                            // immediately available to the next iteration.
                            for _ in 0..length {
                                let slot = (self.written - distance) % self.history.len();
                                self.output(self.history[slot], emit)?;
                            }
                        }
                        Ok(Token::End) => {
                            let (expected, pos) = self.checksum.trailer(self.written);
                            self.phase = Phase::Trailer(expected, pos);
                            break;
                        }
                    }
                }
            }
            Phase::Trailer(expected, pos) => {
                if byte != expected[*pos] {
                    return Err(Invalid.into());
                }
                *pos += 1;
                if *pos == expected.len() {
                    self.phase = Phase::Complete;
                }
            }
            Phase::Complete | Phase::Failed => return Err(Invalid.into()),
        }
        Ok(())
    }

    fn output<E: From<Invalid>>(
        &mut self,
        byte: u8,
        emit: &mut impl FnMut(u8) -> Result<(), E>,
    ) -> Result<(), E> {
        emit(byte)?;
        let slot = self.written % self.history.len();
        self.history[slot] = byte;
        self.written = self.written.checked_add(1).ok_or(Invalid)?;
        self.checksum.update(byte);
        Ok(())
    }
}
