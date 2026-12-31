use super::{Crc32, Invalid};

const FHCRC: u8 = 2;
const EXTRA: u8 = 4;
const NAME: u8 = 8;
const COMMENT: u8 = 16;

#[derive(Default)]
pub(super) struct Header {
    index: usize,
    flags: u8,
    crc: Crc32,
    field: Field,
}

#[derive(Default)]
enum Field {
    #[default]
    Fixed,
    Length,
    High(u8),
    Skip(u16),
    CString,
    Checksum,
    Last,
}

impl Header {
    // Consume optional metadata under the caller's encoded limit. Never
    // retain names or comments, interpret paths or reserve from XLEN.
    pub(super) fn push(&mut self, byte: u8) -> Result<bool, Invalid> {
        if !matches!(self.field, Field::Checksum | Field::Last) {
            self.crc.update(&[byte]);
        }
        match self.field {
            Field::Fixed => {
                match self.index {
                    0 if byte != 0x1f => return Err(Invalid),
                    1 if byte != 0x8b => return Err(Invalid),
                    2 if byte != 8 => return Err(Invalid),
                    3 if byte & 0xe0 != 0 => return Err(Invalid),
                    3 => self.flags = byte,
                    _ => (),
                }
                self.index += 1;
                if self.index < 10 {
                    return Ok(false);
                }
            }
            Field::Length => {
                self.field = Field::High(byte);
                return Ok(false);
            }
            Field::High(lo) => {
                let length = u16::from_le_bytes([lo, byte]);
                if length > 0 {
                    self.field = Field::Skip(length);
                    return Ok(false);
                }
            }
            Field::Skip(n) if n > 1 => {
                self.field = Field::Skip(n - 1);
                return Ok(false);
            }
            Field::CString if byte != 0 => return Ok(false),
            Field::Skip(_) | Field::CString => (),
            Field::Checksum => {
                if byte != self.crc.value() as u8 {
                    return Err(Invalid);
                }
                self.field = Field::Last;
                return Ok(false);
            }
            Field::Last if byte != (self.crc.value() >> 8) as u8 => return Err(Invalid),
            Field::Last => return Ok(true),
        }
        // Optional fields have a fixed order independent of flag bit order.
        for (flag, field) in [
            (EXTRA, Field::Length),
            (NAME, Field::CString),
            (COMMENT, Field::CString),
            (FHCRC, Field::Checksum),
        ] {
            if self.flags & flag != 0 {
                self.flags &= !flag;
                self.field = field;
                return Ok(false);
            }
        }
        Ok(true)
    }
}
