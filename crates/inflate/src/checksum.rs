/// The reflected CRC-32 used by PNG chunks and gzip headers and bodies.
#[derive(Default)]
pub struct Crc32(u32);

impl Crc32 {
    pub fn update(&mut self, bytes: &[u8]) {
        let mut crc = !self.0;
        for &byte in bytes {
            crc = TABLE[usize::from(crc as u8 ^ byte)] ^ (crc >> 8);
        }
        self.0 = !crc;
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}

// Body checks visit every decoded byte. Precompute the eight polynomial
// steps for each low byte once, at a cost of 1 KiB of read-only data.
const TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < table.len() {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ if crc & 1 == 1 { 0xedb88320 } else { 0 };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
};

pub(super) enum Checksum {
    Adler { a: u32, b: u32 },
    Crc(Crc32),
}

impl Checksum {
    pub(super) fn update(&mut self, bytes: &[u8]) {
        match self {
            // The most bytes whose sums fit in 32 bits before a reduction.
            Self::Adler { a, b } => {
                for span in bytes.chunks(5552) {
                    for &byte in span {
                        *a += u32::from(byte);
                        *b += *a;
                    }
                    *a %= 65521;
                    *b %= 65521;
                }
            }
            Self::Crc(crc) => crc.update(bytes),
        }
    }

    pub(super) fn trailer(&self, written: usize) -> ([u8; 8], usize) {
        // Right-align the expected bytes so both formats finish at index 8.
        let mut bytes = [0; 8];
        match self {
            Self::Adler { a, b } => {
                bytes[4..].copy_from_slice(&((b << 16) | a).to_be_bytes());
                (bytes, 4)
            }
            Self::Crc(crc) => {
                bytes[..4].copy_from_slice(&crc.value().to_le_bytes());
                // RFC 1952 defines ISIZE modulo 2^32. Never use it to allocate.
                bytes[4..].copy_from_slice(&(written as u32).to_le_bytes());
                (bytes, 0)
            }
        }
    }
}
