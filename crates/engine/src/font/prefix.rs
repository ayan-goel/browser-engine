use super::{
    Font, Result,
    ascii::Pen,
    shape::{MAX_SCALARS, is_mark},
};

// Reuse short lines after a few letters. Scan at most 31 bytes for a
// separator so ordinary standalone words do not evict a growing line.
// Longer candidates keep the original admission rule without an extra scan.
const MIN_BYTES: usize = 8;
const MIN_WORD_BYTES: usize = 32;

pub(crate) struct Prefix<'a> {
    faces: &'a [Font<'static>],
    face: usize,
    bytes: [u8; MAX_SCALARS],
    len: usize,
    pen: Pen,
    #[cfg(test)]
    pub reused: usize,
}

impl<'a> Prefix<'a> {
    pub fn new(faces: &'a [Font<'static>]) -> Self {
        Self {
            faces,
            face: 0,
            bytes: [0; MAX_SCALARS],
            len: 0,
            pen: Pen::default(),
            #[cfg(test)]
            reused: 0,
        }
    }

    pub fn measure(&mut self, face: usize, text: &str, px: f64) -> Result<f64> {
        let font = &self.faces[face];
        // INVARIANT: The byte bound implies the scalar bound for the whole
        // candidate. Longer UTF-8 strings require the ordinary scalar check.
        if !(MIN_BYTES..=MAX_SCALARS).contains(&text.len())
            || (text.len() < MIN_WORD_BYTES && !text.as_bytes().contains(&b' '))
        {
            return font.measure(text, px);
        }
        let scale = font.scale(px)?;
        // Compare actual bytes even after reallocations, edits and rejected
        // joins. A matching stored string always ends on a scalar boundary.
        let (mut start, initial) =
            if face == self.face && text.as_bytes().starts_with(&self.bytes[..self.len]) {
                (self.len, self.pen)
            } else {
                (0, Pen::default())
            };
        let suffix = &text[start..];
        let pen = if let Some(pen) = font.ascii.extend(font, suffix, initial) {
            pen
        } else if start != 0 && suffix.starts_with(is_mark) {
            // A mark may replace or attach to the previous base. Restart
            // rather than assuming the old glyph or its incoming kern survives.
            start = 0;
            font.position_from(text, scale, Pen::default(), |_| {})?
        } else {
            font.position_from(suffix, scale, initial, |_| {})?
        };
        #[cfg(test)]
        {
            self.reused += start;
        }
        self.bytes[start..text.len()].copy_from_slice(&text.as_bytes()[start..]);
        self.face = face;
        self.len = text.len();
        self.pen = pen;
        Ok(pen.units as f64 * scale)
    }
}
