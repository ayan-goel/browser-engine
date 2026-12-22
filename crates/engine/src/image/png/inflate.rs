#[cfg(test)]
mod tests;

use super::{DecodeError, DecodeError::Malformed, Result};
use ::inflate::{Decoder, Invalid};

impl From<Invalid> for DecodeError {
    fn from(_: Invalid) -> Self {
        Malformed
    }
}

pub(super) fn decode(
    bytes: &[u8],
    mut expected: usize,
    mut emit: impl FnMut(u8) -> Result<()>,
) -> Result<()> {
    let mut decoder = Decoder::zlib();
    decoder.push(bytes, |byte| {
        // INVARIANT: The filtered scanline size is exact. Stop even an
        // overlapping match before it could start another row.
        expected = expected.checked_sub(1).ok_or(Malformed)?;
        emit(byte)
    })?;
    decoder.finish()?;
    if expected != 0 {
        return Err(Malformed);
    }
    Ok(())
}
