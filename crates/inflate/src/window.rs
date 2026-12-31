use super::{Invalid, checksum::Checksum};

/// The longest match of RFC 1951.
pub(super) const LONGEST: usize = 258;
const FRESH: usize = 32 * 1024;

/// Decoded bytes in one line: the part that matches may still refer to and,
/// behind it, what the caller has not received.
pub(super) struct Window {
    bytes: Vec<u8>,
    /// What the stream's header allows a match to reach back.
    reach: usize,
    end: usize,
    sent: usize,
    written: usize,
    pub(super) checksum: Checksum,
}

impl Window {
    pub(super) fn new(checksum: Checksum) -> Self {
        Self {
            bytes: Vec::new(),
            reach: 0,
            end: 0,
            sent: 0,
            written: 0,
            checksum,
        }
    }

    pub(super) fn open(&mut self, reach: usize) {
        self.reach = reach;
        self.bytes = vec![0; reach + FRESH];
    }

    pub(super) fn written(&self) -> usize {
        self.written + (self.end - self.sent)
    }

    /// Room for at least one more token.
    pub(super) fn ready(&self) -> bool {
        self.bytes.len() - self.end >= LONGEST
    }

    pub(super) fn literal(&mut self, byte: u8) {
        self.bytes[self.end] = byte;
        self.end += 1;
    }

    /// Copy as much as fits and return how much that was.
    pub(super) fn stored(&mut self, input: &[u8]) -> usize {
        let count = input.len().min(self.bytes.len() - self.end);
        self.bytes[self.end..][..count].copy_from_slice(&input[..count]);
        self.end += count;
        count
    }

    pub(super) fn copy(&mut self, length: usize, distance: usize) -> Result<(), Invalid> {
        if distance > self.written() || distance > self.reach {
            return Err(Invalid);
        }
        let from = self.end - distance;
        if distance >= length {
            self.bytes.copy_within(from..from + length, self.end);
        } else {
            // Such a match repeats its own output. Double the finished part
            // until it is long enough.
            let mut done = 0;
            while done < length {
                let count = (distance + done).min(length - done);
                self.bytes.copy_within(from..from + count, self.end + done);
                done += count;
            }
        }
        self.end += length;
        Ok(())
    }

    /// Hand over new bytes and keep only what matches can still reach.
    pub(super) fn flush<E: From<Invalid>>(
        &mut self,
        emit: &mut impl FnMut(&[u8]) -> Result<(), E>,
    ) -> Result<(), E> {
        let fresh = &self.bytes[self.sent..self.end];
        if !fresh.is_empty() {
            emit(fresh)?;
            self.checksum.update(fresh);
            self.written = self.written.checked_add(fresh.len()).ok_or(Invalid)?;
            self.sent = self.end;
        }
        if !self.ready() {
            self.bytes.copy_within(self.end - self.reach..self.end, 0);
            self.end = self.reach;
            self.sent = self.reach;
        }
        Ok(())
    }
}
