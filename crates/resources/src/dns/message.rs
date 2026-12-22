use super::{Error, is_literal};
use crate::Origin;

// A fixed message ceiling also bounds the map of legal pointer targets.
// A stricter jump budget bounds repeated work on very short encodings.
const MAX_BYTES: usize = 4096;
const MAX_JUMPS: usize = 16;

pub(super) struct Message<'a> {
    bytes: &'a [u8],
    position: usize,
    boundaries: [bool; MAX_BYTES],
}

impl<'a> Message<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_BYTES {
            return Err(Error::Limit);
        }
        Ok(Self {
            bytes,
            position: 0,
            boundaries: [false; MAX_BYTES],
        })
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn take(&mut self, count: usize) -> Result<&'a [u8], Error> {
        let end = self.position + count;
        let data = self.bytes.get(self.position..end).ok_or(Error::Truncated)?;
        self.position = end;
        Ok(data)
    }

    pub fn word(&mut self) -> Result<u16, Error> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    pub fn name(&mut self) -> Result<String, Error> {
        let start = self.position;
        let mut cursor = start;
        let mut jumps = 0;
        let mut name = String::new();
        loop {
            let head = *self.bytes.get(cursor).ok_or(Error::Truncated)?;
            self.boundaries[cursor] = true;
            cursor += 1;
            match head {
                0 => {
                    if jumps == 0 {
                        self.position = cursor;
                    }
                    break;
                }
                1..=63 => {
                    let end = cursor + usize::from(head);
                    let label = self.bytes.get(cursor..end).ok_or(Error::Truncated)?;
                    append(&mut name, label)?;
                    cursor = end;
                }
                0xc0..=0xff => {
                    let low = *self.bytes.get(cursor).ok_or(Error::Truncated)?;
                    let target = usize::from(u16::from_be_bytes([head & 0x3f, low]));
                    // INVARIANT: Only earlier, fully parsed suffixes may be
                    // reused. This excludes cycles and offsets into raw data.
                    if target >= start || !self.boundaries[target] {
                        return Err(Error::InvalidName);
                    }
                    if jumps == MAX_JUMPS {
                        return Err(Error::Limit);
                    }
                    if jumps == 0 {
                        // Continue the record after the first pointer, even
                        // when its target expands through more pointers.
                        self.position = cursor + 1;
                    }
                    cursor = target;
                    jumps += 1;
                }
                _ => return Err(Error::InvalidName),
            }
        }
        // Apply the same local-name and numeric-host rules to CNAME targets
        // as to planned URLs. They never replace the HTTPS authority.
        Origin::parse("https", &name).map_err(|_| Error::InvalidName)?;
        if is_literal(&name) {
            return Err(Error::InvalidName);
        }
        Ok(name)
    }
}

fn append(name: &mut String, label: &[u8]) -> Result<(), Error> {
    // A literal dot inside a wire label must never compare equal to two
    // separate labels, nor may URL delimiters reach the authority parser.
    if !label
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
    {
        return Err(Error::InvalidName);
    }
    if !name.is_empty() {
        name.push('.');
    }
    // The first length octet and terminating root consume the two bytes
    // missing from dotted form. Charge suffixes again after expansion.
    if name.len() + label.len() > 253 {
        return Err(Error::Limit);
    }
    name.extend(label.iter().map(|b| b.to_ascii_lowercase() as char));
    Ok(())
}
