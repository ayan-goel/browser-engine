use crate::{Error, Result};

/// A nested vector cannot read through its declared boundary.
pub(crate) struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(count).ok_or(Error::Length)?;
        self.0 = tail;
        Ok(head)
    }

    pub fn short(&mut self) -> Result<u16> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    pub fn vector(&mut self) -> Result<&'a [u8]> {
        let len = self.short()?;
        self.take(usize::from(len))
    }

    pub fn long_vector(&mut self) -> Result<&'a [u8]> {
        let len = length24(self.take(3)?);
        self.take(len)
    }

    pub fn finish(self) -> Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Error::Length)
        }
    }
}

pub fn length24(bytes: &[u8]) -> usize {
    u32::from_be_bytes([0, bytes[0], bytes[1], bytes[2]]) as usize
}

pub fn vector(bytes: &[u8]) -> Result<Vec<u8>> {
    let len = u16::try_from(bytes.len()).map_err(|_| Error::Length)?;
    Ok([len.to_be_bytes().as_slice(), bytes].concat())
}

pub fn message(kind: u8, body: &[u8]) -> Result<Vec<u8>> {
    // Both outbound messages fit in a single record and a 16-bit length.
    Ok([&[kind, 0][..], &vector(body)?].concat())
}
