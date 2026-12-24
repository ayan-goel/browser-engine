//! A strict cursor over the DER needed to rebuild a precertificate.

pub(in super::super) const INTEGER: u8 = 0x02;
pub(in super::super) const BITS: u8 = 0x03;
pub(in super::super) const OCTETS: u8 = 0x04;
pub(in super::super) const OID: u8 = 0x06;
pub(in super::super) const SEQUENCE: u8 = 0x30;

/// Leaves are bounded to 65,535 bytes and reviewed revocation lists to 4 MiB,
/// so no valid length needs more than three octets. Longer forms are refused.
pub(in super::super) struct Der<'a>(pub &'a [u8]);

impl<'a> Der<'a> {
    /// Returns the body of the next element when it has this tag. The cursor does not move
    /// on a different tag, which is how optional fields are skipped.
    pub fn optional(&mut self, tag: u8) -> Option<&'a [u8]> {
        // Only single-byte tags are ever requested, so a multi-byte tag
        // cannot match and the remaining input is refused by the caller.
        let (&found, rest) = self.0.split_first()?;
        if found != tag {
            return None;
        }
        let (header, len) = match *rest {
            [short @ 0..=0x7f, ..] => (2, usize::from(short)),
            // INVARIANT: Accept the minimal length form only. Another form
            // of the same value would change the bytes that a log signed.
            [0x81, len @ 0x80..=0xff, ..] => (3, usize::from(len)),
            [0x82, high @ 1..=0xff, low, ..] => (4, usize::from(u16::from_be_bytes([high, low]))),
            // Only a revocation list is long enough to contain this element.
            [0x83, high @ 1..=0xff, middle, low, ..] => {
                (5, u32::from_be_bytes([0, high, middle, low]) as usize)
            }
            _ => return None,
        };
        let (whole, tail) = self.0.split_at_checked(header + len)?;
        self.0 = tail;
        Some(&whole[header..])
    }

    pub fn finished(&self) -> bool {
        self.0.is_empty()
    }
}

/// Reads an input that must hold exactly one element.
pub(in super::super) fn only(bytes: &[u8], tag: u8) -> Option<&[u8]> {
    let mut der = Der(bytes);
    let body = der.optional(tag)?;
    der.finished().then_some(body)
}

/// Encodes one element from parts that together fit the two-octet length.
pub(in super::super) fn wrap(tag: u8, parts: &[&[u8]]) -> Option<Vec<u8>> {
    let len = u16::try_from(parts.iter().map(|part| part.len()).sum::<usize>()).ok()?;
    let [high, low] = len.to_be_bytes();
    let mut out = Vec::with_capacity(4 + usize::from(len));
    out.push(tag);
    match len {
        0..=0x7f => out.push(low),
        0x80..=0xff => out.extend([0x81, low]),
        _ => out.extend([0x82, high, low]),
    }
    for part in parts {
        out.extend_from_slice(part);
    }
    Some(out)
}
