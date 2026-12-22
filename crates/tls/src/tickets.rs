use crate::{
    Error, MAX_FRAGMENT, Result,
    wire::{Reader, length24},
};

// Bound post-handshake work independently of HTTP and record sizes. At most
// one ticket is buffered and even its handshake header counts toward 16 KiB.
#[derive(Default)]
pub(super) struct Tickets {
    pending: Vec<u8>,
    count: u8,
}

impl Tickets {
    pub fn incomplete(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn push(&mut self, mut fragment: &[u8]) -> Result<()> {
        if fragment.is_empty() {
            return Err(Error::Unexpected);
        }
        while !fragment.is_empty() {
            if self.count >= 8 {
                return Err(Error::Limit);
            }
            if self.pending.is_empty() && fragment[0] != 4 {
                return Err(Error::Unexpected);
            }
            if self.pending.len() < 4 {
                let n = fragment.len().min(4 - self.pending.len());
                self.pending.extend_from_slice(&fragment[..n]);
                fragment = &fragment[n..];
                if self.pending.len() < 4 {
                    return Ok(());
                }
            }
            let length = 4 + length24(&self.pending[1..4]);
            if length > MAX_FRAGMENT {
                return Err(Error::Limit);
            }
            // Reserve only after validating the header. Geometric growth
            // across irregular record splits can overshoot the message cap.
            let remaining = length - self.pending.len();
            self.pending.reserve_exact(remaining);
            let n = fragment.len().min(remaining);
            self.pending.extend_from_slice(&fragment[..n]);
            fragment = &fragment[n..];
            if self.pending.len() == length {
                validate(&self.pending[4..])?;
                // INVARIANT: No completed ticket or resumption key survives.
                self.pending = Vec::new();
                self.count += 1;
            }
        }
        Ok(())
    }
}

fn validate(body: &[u8]) -> Result<()> {
    let mut reader = Reader(body);
    let lifetime = reader.take(4)?.try_into().map_err(|_| Error::Length)?;
    // RFC 8446 §4.6.1 caps issuance at seven days. Zero means discard.
    if u32::from_be_bytes(lifetime) > 7 * 24 * 60 * 60 {
        return Err(Error::Unexpected);
    }
    reader.take(4)?; // ticket_age_add is opaque without resumption.
    let nonce_len = reader.take(1)?[0];
    reader.take(usize::from(nonce_len))?;
    if reader.vector()?.is_empty() {
        return Err(Error::Length);
    }
    let mut extensions = Reader(reader.vector()?);
    reader.finish()?;

    // Bound duplicate detection even for a stream of empty extensions.
    let mut seen = Vec::new();
    while !extensions.0.is_empty() {
        if seen.len() == 16 {
            return Err(Error::Limit);
        }
        let kind = extensions.short()?;
        let value = extensions.vector()?;
        if seen.contains(&kind) {
            return Err(Error::Unexpected);
        }
        seen.push(kind);
        // Ignore unknown ticket extensions (§4.6.1). Recognized handshake
        // extensions are forbidden here except the four-byte early_data hint.
        match kind {
            42 if value.len() == 4 => {}
            0 | 1 | 5 | 10 | 13..=16 | 18..=21 | 27 | 28 | 35 | 41..=45 | 47..=51 => {
                return Err(Error::Unexpected);
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
