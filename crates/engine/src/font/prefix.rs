use super::{Font, Result, ascii::Pen, shape::MAX_SCALARS};

// Long normal-flow lines are interleaved with isolated words and spaces.
// Leave short measurements on their original path to avoid evicting the line.
const MIN_BYTES: usize = 32;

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
        if !(MIN_BYTES..=MAX_SCALARS).contains(&text.len()) {
            return font.measure(text, px);
        }
        let scale = font.scale(px)?;
        // Compare actual bytes even after reallocations, edits and rejected
        // joins. A matching stored string always ends on a scalar boundary.
        let (start, initial) =
            if face == self.face && text.as_bytes().starts_with(&self.bytes[..self.len]) {
                (self.len, self.pen)
            } else {
                (0, Pen::default())
            };
        let Some(pen) = font.ascii.extend(font, &text[start..], initial) else {
            // A leading combining mark can replace the last prefix glyph.
            // Let full positioning handle composition, fallback and errors.
            return font.position(text, px, |_| {});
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
