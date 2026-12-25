use super::input::{DOCUMENTS, MAX_TABS, label};
use super::{Bookmark, Error, Positions, Snapshot};

// All three names at 64 bytes and all 16 tabs fit in 249 bytes. Reject
// larger files before decoding and never allocate from an unchecked count.
pub(super) const LIMIT: usize = 256;
const MAGIC: &[u8] = b"BEPR";
const VERSION: u8 = 2;
// Version 1 had visits without positions. It is still read, and the next
// committed edit replaces it whole. Version 1 readers refuse version 2.
const BEFORE_POSITIONS: u8 = 1;
const NO_POSITION: u16 = u16::MAX;

pub(super) fn encode(p: &Snapshot) -> Vec<u8> {
    let mut bytes = MAGIC.to_vec();
    bytes.push(VERSION);
    bytes.extend(p.revision.to_le_bytes());
    bytes.extend([p.recording as u8, p.restoring as u8]);
    bytes.push(p.history.len() as u8);
    for key in &p.history {
        bytes.push(id(key));
        bytes.extend(p.position(key).unwrap_or(NO_POSITION).to_le_bytes());
    }
    bytes.push(p.bookmarks.len() as u8);
    for item in &p.bookmarks {
        bytes.extend([id(item.key), item.label.len() as u8]);
        bytes.extend(item.label.as_bytes());
    }
    bytes.push(p.tabs.len() as u8);
    bytes.extend(p.tabs.iter().map(|key| id(key)));
    bytes.extend(checksum(&bytes).to_le_bytes());
    bytes
}

fn id(key: &str) -> u8 {
    // Only validated keys enter the private fields of a Snapshot.
    DOCUMENTS
        .iter()
        .position(|&url| url == key)
        .expect("fixture key") as u8
        + 1
}

fn checksum(bytes: &[u8]) -> u64 {
    // FNV-1a detects accidental changes to otherwise valid values. It does
    // not authenticate a writer. Treat even matching payloads as untrusted.
    bytes.iter().fold(0xcbf29ce484222325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

pub(super) fn decode(bytes: &[u8]) -> Result<Snapshot, Error> {
    if bytes.len() > LIMIT {
        return Err(Error::Limit);
    }
    let mut data = bytes.strip_prefix(MAGIC).ok_or(Error::Damaged)?;
    let version = byte(&mut data)?;
    if !matches!(version, BEFORE_POSITIONS | VERSION) {
        return Err(Error::Version);
    }
    let (payload, sum) = data.split_last_chunk::<8>().ok_or(Error::Damaged)?;
    if checksum(&bytes[..bytes.len() - 8]) != u64::from_le_bytes(*sum) {
        return Err(Error::Damaged);
    }
    let (revision, mut rest) = payload.split_first_chunk::<8>().ok_or(Error::Damaged)?;
    let revision = u64::from_le_bytes(*revision);
    let recording = flag(&mut rest)?;
    let restoring = flag(&mut rest)?;
    let mut history = Vec::new();
    let mut positions = Positions::default();
    for _ in 0..byte(&mut rest)? {
        let key = key(&mut rest)?;
        if history.contains(&key) {
            return Err(Error::Damaged);
        }
        history.push(key);
        if version == BEFORE_POSITIONS {
            continue;
        }
        let (raw, tail) = rest.split_first_chunk::<2>().ok_or(Error::Damaged)?;
        rest = tail;
        match u16::from_le_bytes(*raw) {
            NO_POSITION => (),
            value => positions.set(key, value).map_err(|_| Error::Damaged)?,
        }
    }
    let mut bookmarks = Vec::<Bookmark>::new();
    for _ in 0..byte(&mut rest)? {
        let key = key(&mut rest)?;
        if bookmarks.iter().any(|b| b.key == key) {
            return Err(Error::Damaged);
        }
        let length = byte(&mut rest)? as usize;
        let (raw, tail) = rest.split_at_checked(length).ok_or(Error::Damaged)?;
        rest = tail;
        let text = std::str::from_utf8(raw).map_err(|_| Error::Damaged)?;
        let label = if text.is_empty() {
            String::new()
        } else {
            label(text).map_err(|_| Error::Damaged)?
        };
        bookmarks.push(Bookmark { key, label });
    }
    let count = byte(&mut rest)? as usize;
    if revision == 0 || count > MAX_TABS || (!restoring && count > 0) || count != rest.len() {
        return Err(Error::Damaged);
    }
    let tabs = (0..count)
        .map(|_| key(&mut rest))
        .collect::<Result<_, _>>()?;
    Ok(Snapshot {
        revision,
        recording,
        restoring,
        history,
        positions,
        bookmarks,
        tabs,
    })
}

fn byte(data: &mut &[u8]) -> Result<u8, Error> {
    let (&value, tail) = data.split_first().ok_or(Error::Damaged)?;
    *data = tail;
    Ok(value)
}

fn key(data: &mut &[u8]) -> Result<&'static str, Error> {
    let index = byte(data)?.checked_sub(1).ok_or(Error::Damaged)?;
    DOCUMENTS.get(index as usize).copied().ok_or(Error::Damaged)
}

fn flag(data: &mut &[u8]) -> Result<bool, Error> {
    match byte(data)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Error::Damaged),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{Change::*, Mode};

    #[test]
    fn maximal_snapshot_survives_exactly_and_every_truncation_fails() {
        let mut p = Snapshot::default();
        p.apply(RecordHistory(true)).unwrap();
        for key in DOCUMENTS {
            p.apply(Visit(key)).unwrap();
            p.apply(Position(key, 1000)).unwrap();
            p.apply(ConfirmBookmark(key)).unwrap();
            p.apply(Rename(key, &"é".repeat(32))).unwrap();
        }
        p.apply(Restore(true)).unwrap();
        p.apply(SaveTabs(&[DOCUMENTS[0]; MAX_TABS])).unwrap();
        p.revision = u64::MAX;
        let bytes = encode(&p);
        assert_eq!(bytes.len(), 249);
        assert_eq!(decode(&bytes), Ok(p.clone()));
        for cut in 0..bytes.len() {
            assert!(decode(&bytes[..cut]).is_err());
        }
        assert_eq!(
            p.next(Mode::Normal, u64::MAX, ClearHistory),
            Err(Error::Limit)
        );
    }

    #[test]
    fn reject_valid_checksums_over_invalid_records() {
        // Seed the header and sign off on malformed contents to test the
        // parser independently of the accidental corruption check.
        let p = Snapshot {
            revision: 1,
            ..Snapshot::default()
        };
        for body in [
            &[0, 0, 0, 0, 1, 1][..],            // Restoration disabled.
            &[2, 0, 0, 0, 0],                   // Invalid boolean.
            &[0, 0, 1, 0, 0, 0],                // Unknown ID.
            &[0, 0, 2, 1, 0, 0, 1, 0, 0, 0, 0], // Duplicate visit.
            &[1, 0, 1, 1, 0xe9, 3, 0, 0],       // Position past the end.
            &[1, 0, 1, 1, 0],                   // Half a position.
            &[0, 0, 0, 2, 1, 0, 1, 0, 0],       // Duplicate bookmark.
            &[0, 0, 0, 1, 1, 1, b'@', 0],       // Forbidden label.
            &[0, 0, 0, 1, 1, 1, 255, 0],        // Invalid UTF-8.
            &[0, 1, 0, 0, 0, 1],                // Surplus bytes.
        ] {
            let mut bytes = encode(&p)[..13].to_vec();
            bytes.extend(body);
            bytes.extend(checksum(&bytes).to_le_bytes());
            assert_eq!(decode(&bytes), Err(Error::Damaged));
        }
    }
}
