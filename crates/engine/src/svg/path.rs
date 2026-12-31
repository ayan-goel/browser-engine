//! Path data, flattened while it is read. The caller chooses how far a
//! chord may stray from its curve.
mod pen;
use super::{Contours, Matrix, Point};
pub(super) use pen::Pen;

/// Every number in a list that commas or spaces separate.
pub(super) fn numbers(text: &str) -> Option<Vec<f64>> {
    let mut reader = Reader(text.as_bytes());
    let mut found = Vec::new();
    loop {
        reader.space();
        if reader.0.is_empty() {
            return Some(found);
        }
        found.push(reader.number()?);
        if found.len() > 100_000 {
            return None;
        }
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn space(&mut self) {
        while let [b' ' | b',' | b'\t' | b'\n' | b'\r' | b'\x0c', rest @ ..] = self.0 {
            self.0 = rest;
        }
    }

    /// Numbers may touch, as in `1.5.5-2`, which reads as three.
    fn number(&mut self) -> Option<f64> {
        self.space();
        let bytes = self.0;
        let mut at = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
        let digits = |at: &mut usize| {
            let start = *at;
            while bytes.get(*at).is_some_and(u8::is_ascii_digit) {
                *at += 1;
            }
            *at > start
        };
        let whole = digits(&mut at);
        let mut fraction = false;
        if bytes.get(at) == Some(&b'.') {
            at += 1;
            fraction = digits(&mut at);
        }
        if !whole && !fraction {
            return None;
        }
        if matches!(bytes.get(at), Some(b'e' | b'E')) {
            let mut end = at + 1 + usize::from(matches!(bytes.get(at + 1), Some(b'+' | b'-')));
            if digits(&mut end) {
                at = end;
            }
        }
        self.0 = &bytes[at..];
        let text = std::str::from_utf8(&bytes[..at]).ok()?;
        text.parse::<f64>().ok().filter(|n| n.is_finite())
    }

    /// Arc flags are single digits and need no separator.
    fn flag(&mut self) -> Option<bool> {
        self.space();
        let [digit @ (b'0' | b'1'), rest @ ..] = self.0 else {
            return None;
        };
        self.0 = rest;
        Some(*digit == b'1')
    }

    fn pair(&mut self) -> Option<Point> {
        Some((self.number()?, self.number()?))
    }
}
