/// The reflected CRC-32 used by PNG chunks and gzip headers and bodies.
#[derive(Default)]
pub struct Crc32(u32);

impl Crc32 {
    pub fn update(&mut self, byte: u8) {
        let crc = !self.0;
        self.0 = !(TABLE[usize::from(crc as u8 ^ byte)] ^ (crc >> 8));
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
    pub(super) fn update(&mut self, byte: u8) {
        match self {
            Self::Adler { a, b } => {
                *a = (*a + u32::from(byte)) % 65521;
                *b = (*b + *a) % 65521;
            }
            Self::Crc(crc) => crc.update(byte),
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
