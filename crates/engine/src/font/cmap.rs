use super::{
    FontError::*,
    Result,
    sfnt::{bytes, long, unsigned},
};

pub(super) struct Cmap<'a> {
    data: &'a [u8],
    groups: usize,
    full: bool,
}

impl<'a> Cmap<'a> {
    pub fn new(table: &'a [u8]) -> Result<Self> {
        if unsigned(table, 0)? != 0 {
            return Err(Unsupported);
        }
        let records = bytes(table, 4, unsigned(table, 2)? as usize * 8)?;
        let mut bmp = None;
        for record in records.as_chunks::<8>().0 {
            match (unsigned(record, 0)?, unsigned(record, 2)?) {
                (0, 0..=4 | 6) | (3, 1 | 10) => {}
                _ => continue,
            }
            let data = table.get(long(record, 4)? as usize..).ok_or(Malformed)?;
            match unsigned(data, 0)? {
                12 => return Self::parse(data, true),
                4 => bmp = Some(data),
                _ => {}
            }
        }
        Self::parse(bmp.ok_or(Unsupported)?, false)
    }

    fn parse(data: &'a [u8], full: bool) -> Result<Self> {
        let (data, groups) = if full {
            let data = bytes(data, 0, long(data, 4)? as usize)?;
            let n = long(data, 12)? as usize;
            if n > (data.len() - 16) / 12 {
                return Err(Malformed);
            }
            (data, n)
        } else {
            let data = bytes(data, 0, unsigned(data, 2)? as usize)?;
            let twice = unsigned(data, 6)? as usize;
            if !twice.is_multiple_of(2) || data.len() < 16 + 4 * twice {
                return Err(Malformed);
            }
            (data, twice / 2)
        };
        let map = Self { data, groups, full };
        let mut previous = None;
        for i in 0..groups {
            let (first, last) = map.range(i)?;
            if first > last || last > 0x10ffff || previous.is_some_and(|p| p >= first) {
                return Err(Malformed);
            }
            previous = Some(last);
        }
        Ok(map)
    }

    fn range(&self, i: usize) -> Result<(u32, u32)> {
        if self.full {
            Ok((long(self.data, 16 + i * 12)?, long(self.data, 20 + i * 12)?))
        } else {
            Ok((
                unsigned(self.data, 16 + 2 * (self.groups + i))?.into(),
                unsigned(self.data, 14 + 2 * i)?.into(),
            ))
        }
    }

    pub fn lookup(&self, ch: char) -> Result<u16> {
        let code = u32::from(ch);
        let (mut low, mut high) = (0, self.groups);
        while low < high {
            let i = (low + high) / 2;
            let (first, last) = self.range(i)?;
            if code < first {
                high = i;
            } else if code > last {
                low = i + 1;
            } else if self.full {
                let id = long(self.data, 24 + i * 12)?
                    .checked_add(code - first)
                    .ok_or(Malformed)?;
                return id.try_into().map_err(|_| Malformed);
            } else {
                // Format 4 offsets are relative to their own word. A zero
                // glyph-array entry remains missing even with a nonzero delta.
                let pos = 16 + 2 * (3 * self.groups + i);
                let offset = unsigned(self.data, pos)? as usize;
                let delta = unsigned(self.data, pos - self.groups * 2)?;
                if offset == 0 {
                    return Ok((code as u16).wrapping_add(delta));
                }
                let id = unsigned(self.data, pos + offset + 2 * (code - first) as usize)?;
                return Ok(if id == 0 { 0 } else { id.wrapping_add(delta) });
            }
        }
        Ok(0)
    }
}
