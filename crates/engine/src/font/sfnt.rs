use super::{FontError::*, Result};

pub(super) fn bytes(data: &[u8], offset: usize, len: usize) -> Result<&[u8]> {
    data.get(offset..)
        .and_then(|s| s.get(..len))
        .ok_or(Malformed)
}

pub(super) fn unsigned(data: &[u8], pos: usize) -> Result<u16> {
    let b = bytes(data, pos, 2)?;
    Ok(u16::from_be_bytes([b[0], b[1]]))
}

pub(super) fn signed(data: &[u8], pos: usize) -> Result<i16> {
    Ok(unsigned(data, pos)? as i16)
}

pub(super) fn long(data: &[u8], pos: usize) -> Result<u32> {
    let b = bytes(data, pos, 4)?;
    Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

pub(super) struct Directory<'a>(Vec<(&'a [u8], &'a [u8])>);

impl<'a> Directory<'a> {
    pub fn new(data: &'a [u8]) -> Result<Self> {
        // Limit the directory independently of file size. Linear tag lookup
        // stays small even when many records point at the same payload.
        if data.len() > 8 * 1024 * 1024 || unsigned(data, 4)? > 256 {
            return Err(Limit);
        }
        if !matches!(&data[..4], b"\0\x01\0\0" | b"true") {
            return Err(Unsupported);
        }
        let records = bytes(data, 12, unsigned(data, 4)? as usize * 16)?;
        let mut tables = Self(Vec::new());
        for record in records.as_chunks::<16>().0 {
            let tag = &record[..4];
            if tables.find(tag).is_some() {
                return Err(Malformed);
            }
            let table = bytes(data, long(record, 8)? as usize, long(record, 12)? as usize)?;
            tables.0.push((tag, table));
        }
        Ok(tables)
    }

    pub fn find(&self, name: &[u8]) -> Option<&'a [u8]> {
        self.0
            .iter()
            .find(|(tag, _)| *tag == name)
            .map(|(_, data)| *data)
    }

    pub fn require(&self, name: &[u8]) -> Result<&'a [u8]> {
        self.find(name).ok_or(Malformed)
    }
}

// Apply only conventional horizontal format 0 kerning. Vertical, cross-stream
// and Apple subtables require different positioning rules.
pub(super) fn kern(table: Option<&[u8]>) -> Result<&[u8]> {
    let Some(data) = table else { return Ok(&[]) };
    if unsigned(data, 0)? != 0 {
        return Ok(&[]);
    }
    let mut pos = 4;
    for _ in 0..unsigned(data, 2)? {
        let sub = bytes(data, pos, unsigned(data, pos + 2)? as usize)?;
        if unsigned(sub, 4)? == 1 {
            return bytes(sub, 14, unsigned(sub, 6)? as usize * 6);
        }
        pos += sub.len();
    }
    Ok(&[])
}
