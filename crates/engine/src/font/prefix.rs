use super::{
    Font, Result,
    ascii::Pen,
    shape::{MAX_SCALARS, is_mark},
};
use std::cell::RefCell;

// Reuse short lines after a few letters. Scan at most 31 bytes for a
// separator so ordinary standalone words do not evict a growing line.
// Longer candidates keep the original admission rule without an extra scan.
const MIN_BYTES: usize = 8;
const MIN_WORD_BYTES: usize = 32;

pub(crate) struct Prefix<'a> {
    faces: &'a [Font<'static>],
    saved: RefCell<Option<Saved>>,
    #[cfg(test)]
    pub reused: std::cell::Cell<usize>,
}

struct Saved {
    face: usize,
    bytes: [u8; MAX_SCALARS],
    len: usize,
    pen: Pen,
}

impl<'a> Prefix<'a> {
    pub fn new(faces: &'a [Font<'static>]) -> Self {
        Self {
            faces,
            saved: RefCell::new(None),
            #[cfg(test)]
            reused: std::cell::Cell::new(0),
        }
    }

    // Keep the short-run dispatch available to the layout callback without
    // duplicating the larger prefix update at each call site.
    #[inline]
    pub fn measure(&self, face: usize, text: &str, px: f64) -> Result<f64> {
        let font = &self.faces[face];
        // INVARIANT: The byte bound implies the scalar bound for the whole
        // candidate. Longer UTF-8 strings require the ordinary scalar check.
        if !(MIN_BYTES..=MAX_SCALARS).contains(&text.len())
            || (text.len() < MIN_WORD_BYTES && !text.as_bytes().contains(&b' '))
        {
            return font.measure(text, px);
        }
        self.joined(font, face, text, px)
    }

    fn joined(&self, font: &Font<'_>, face: usize, text: &str, px: f64) -> Result<f64> {
        let scale = font.scale(px)?;
        // Short standalone spans neither read nor replace the key. Keep the
        // borrow and 4 KiB initialization off that path, even on text-only rows.
        let mut state = self.saved.borrow_mut();
        let saved = state.get_or_insert_with(|| Saved {
            face,
            bytes: [0; MAX_SCALARS],
            len: 0,
            pen: Pen::default(),
        });
        // Compare actual bytes even after reallocations, edits and rejected
        // joins. A matching stored string always ends on a scalar boundary.
        let (mut start, initial) =
            if face == saved.face && text.as_bytes().starts_with(&saved.bytes[..saved.len]) {
                (saved.len, saved.pen)
            } else {
                (0, Pen::default())
            };
        let suffix = &text[start..];
        let pen = if let Some(pen) = font.ascii().extend(font, suffix, initial) {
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
            self.reused.set(self.reused.get() + start);
        }
        saved.bytes[start..text.len()].copy_from_slice(&text.as_bytes()[start..]);
        saved.face = face;
        saved.len = text.len();
        saved.pen = pen;
        Ok(pen.units as f64 * scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_words_and_refusals_leave_the_key_uninitialized() {
        let faces = [Font::bundled().unwrap()];
        let prefix = Prefix::new(&faces);
        // Ineligible runs still use the full scalar limit, including multibyte
        // text that is too long to retain but legal to measure.
        for text in [
            "",
            " ",
            "x",
            "AV A To",
            &"A".repeat(31),
            &"é".repeat(4096),
            &"x".repeat(4097),
        ] {
            assert_eq!(prefix.measure(0, text, 13.7), faces[0].measure(text, 13.7));
        }
        assert!(prefix.measure(0, "A To AVA", f64::NAN).is_err());
        assert!(prefix.saved.borrow().is_none());
        prefix.measure(0, "A To AVA", 16.).unwrap();
        assert!(prefix.saved.borrow().is_some());
    }
}
