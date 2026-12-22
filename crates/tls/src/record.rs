use crate::{Error, MAX_FRAGMENT, Result, record_len, wire::vector};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey};

pub fn check(record: &[u8]) -> Result<()> {
    if record_len(record)? != record.len() {
        return Err(Error::Length);
    }
    Ok(())
}

pub fn plaintext(message: &[u8]) -> Result<Vec<u8>> {
    Ok([&[22, 3, 1][..], &vector(message)?].concat())
}

/// One direction and key epoch only. Keep the counter inseparable from its key.
pub struct Traffic {
    key: LessSafeKey,
    iv: [u8; 12],
    sequence: u64,
}

impl Traffic {
    pub fn new(key: UnboundKey, iv: [u8; 12]) -> Self {
        Self {
            key: LessSafeKey::new(key),
            iv,
            sequence: 0,
        }
    }

    fn nonce(&mut self) -> Result<Nonce> {
        // INVARIANT: Never clone this state or retry a nonce, including on
        // failure. RFC 8446 §5.3 masks the low 64 bits of the fixed IV.
        // Stop well before the AES-GCM usage limit (§5.5). The static
        // profile has no KeyUpdate and counts even empty data and alerts.
        if self.sequence >= 4096 {
            return Err(Error::Limit);
        }
        let mut nonce = self.iv;
        for (byte, mask) in nonce[4..].iter_mut().zip(self.sequence.to_be_bytes()) {
            *byte ^= mask;
        }
        self.sequence += 1;
        Ok(Nonce::assume_unique_for_key(nonce))
    }

    pub fn open(&mut self, record: &[u8]) -> Result<(u8, Vec<u8>)> {
        check(record)?;
        if record[0] != 23 {
            return Err(Error::Unexpected);
        }
        let (header, body) = record.split_at(5);
        let mut data = body.to_vec();
        let nonce = self.nonce()?;
        let clear = self
            .key
            .open_in_place(nonce, Aad::from(header), &mut data)?;
        // Scan only authenticated plaintext, excluding the GCM tag.
        let end = clear
            .iter()
            .rposition(|b| *b != 0)
            .ok_or(Error::Unexpected)?;
        let kind = clear[end];
        data.truncate(end);
        Ok((kind, data))
    }

    pub fn seal(&mut self, kind: u8, bytes: &[u8]) -> Result<Vec<u8>> {
        if bytes.len() > MAX_FRAGMENT {
            return Err(Error::Length);
        }
        let mut body = bytes.to_vec();
        body.push(kind);
        let mut record = vec![23, 3, 3];
        record.extend(((body.len() + 16) as u16).to_be_bytes());
        let nonce = self.nonce()?;
        self.key
            .seal_in_place_append_tag(nonce, Aad::from(&record), &mut body)?;
        record.extend(body);
        Ok(record)
    }
}
