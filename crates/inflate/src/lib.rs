//! Incremental, I/O-free RFC 1950, 1951 and 1952 decoding.
#![forbid(unsafe_code)]

mod bits;
mod blocks;
mod checksum;
mod dynamic;
mod gzip;
mod huffman;
mod matches;
mod window;

use Fault::Malformed;
use blocks::{Blocks, Stop};
use checksum::Checksum;
pub use checksum::Crc32;
use window::Window;

#[derive(Debug)]
enum Fault {
    NeedInput,
    Malformed,
}

type Result<T, E = Fault> = std::result::Result<T, E>;

#[derive(Debug, Eq, PartialEq)]
pub struct Invalid;

/// One stream. The owner bounds input and must charge each emitted span
/// before buffering it. Keep all output private until finish succeeds.
pub struct Decoder {
    phase: Phase,
    blocks: Blocks,
    window: Window,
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
            window: Window::new(checksum),
        }
    }

    /// Any failure, including rejection by the sink, permanently retires
    /// this decoder. Drop it between reads to cancel without further output.
    /// The sink receives every byte that the input so far determines.
    pub fn push<E: From<Invalid>>(
        &mut self,
        bytes: &[u8],
        mut emit: impl FnMut(&[u8]) -> Result<(), E>,
    ) -> Result<(), E> {
        if matches!(self.phase, Phase::Failed) {
            return Err(Invalid.into());
        }
        let result = self.consume(bytes, &mut emit);
        if result.is_err() {
            self.phase = Phase::Failed;
        }
        result
    }

    pub fn finish(self) -> Result<(), Invalid> {
        match self.phase {
            Phase::Complete => Ok(()),
            _ => Err(Invalid),
        }
    }

    fn consume<E: From<Invalid>>(
        &mut self,
        mut input: &[u8],
        emit: &mut impl FnMut(&[u8]) -> Result<(), E>,
    ) -> Result<(), E> {
        loop {
            if !matches!(self.phase, Phase::Deflate) {
                let Some((&byte, rest)) = input.split_first() else {
                    return Ok(());
                };
                self.frame(byte)?;
                input = rest;
                continue;
            }
            let stop = self.blocks.run(&mut input, &mut self.window);
            let stop = stop.map_err(|_| Invalid)?;
            self.window.flush(emit)?;
            match stop {
                Stop::Input => return Ok(()),
                // Buffered bits can fill many more windows after the input
                // has run out, as one of them may stand for 258 bytes.
                Stop::Output => {}
                Stop::End => {
                    let written = self.window.written();
                    let (expected, pos) = self.window.checksum.trailer(written);
                    self.phase = Phase::Trailer(expected, pos);
                    // The bit buffer can hold the first bytes of the trailer.
                    while let Some(byte) = self.blocks.leftover() {
                        self.frame(byte)?;
                    }
                }
            }
        }
    }

    /// One byte outside the compressed blocks.
    fn frame(&mut self, byte: u8) -> Result<(), Invalid> {
        match &mut self.phase {
            Phase::Zlib => self.phase = Phase::Flags(byte),
            Phase::Gzip(header) => {
                if header.push(byte)? {
                    self.window.open(32 * 1024);
                    self.phase = Phase::Deflate;
                }
            }
            Phase::Flags(cmf) => {
                // No preset dictionary. Honor even small advertised windows
                // when validating backward references.
                if *cmf & 15 != 8
                    || *cmf >> 4 > 7
                    || byte & 32 != 0
                    || u16::from_be_bytes([*cmf, byte]) % 31 != 0
                {
                    return Err(Invalid);
                }
                self.window.open(1 << (8 + (*cmf >> 4)));
                self.phase = Phase::Deflate;
            }
            Phase::Trailer(expected, pos) => {
                if byte != expected[*pos] {
                    return Err(Invalid);
                }
                *pos += 1;
                if *pos == expected.len() {
                    self.phase = Phase::Complete;
                }
            }
            Phase::Deflate | Phase::Complete | Phase::Failed => return Err(Invalid),
        }
        Ok(())
    }
}
