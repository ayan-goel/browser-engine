use super::PaintError;
use crate::font::{Mask, Spacing};
use std::collections::VecDeque;

const MAX_RUNS: usize = 512;
const MAX_BYTES: usize = 16 << 20;

struct Entry {
    face: usize,
    size: f64,
    spacing: Spacing,
    text: String,
    mask: Mask,
}

impl Entry {
    fn bytes(&self) -> usize {
        self.text.capacity() + self.mask.alpha.capacity()
    }
}

#[derive(Default)]
pub(super) struct Masks {
    entries: VecDeque<Entry>,
    bytes: usize,
}

impl Masks {
    pub fn get(
        &mut self,
        face: usize,
        size: f64,
        text: &str,
        rasterize: impl FnOnce() -> Result<Mask, PaintError>,
    ) -> Result<&Mask, PaintError> {
        self.spaced(face, size, Spacing::default(), text, rasterize)
    }

    /// Key rendered text and physical spacing, never the source characters.
    pub fn spaced(
        &mut self,
        face: usize,
        size: f64,
        spacing: Spacing,
        text: &str,
        rasterize: impl FnOnce() -> Result<Mask, PaintError>,
    ) -> Result<&Mask, PaintError> {
        // Scroll and recoloring change placement and blending only. Exact
        // physical size and face identity prevent zoom or style aliasing.
        if let Some(i) = self.entries.iter().position(|entry| {
            entry.face == face
                && entry.size == size
                && entry.spacing == spacing
                && entry.text == text
        }) {
            return Ok(&self.entries[i].mask);
        }

        // Rasterize before touching resident entries. A cancelled run never
        // displaces valid ink, and the font limits also bound this key copy.
        let mask = rasterize()?;
        let entry = Entry {
            face,
            size,
            spacing,
            text: text.into(),
            mask,
        };
        let cost = entry.bytes();
        if cost > MAX_BYTES {
            return Err(PaintError::Limit);
        }
        // Whitespace may own an empty mask. Charge both payload bytes and
        // slots so metadata is bounded even on blank preformatted lines.
        while self.entries.len() >= MAX_RUNS || self.bytes > MAX_BYTES - cost {
            let oldest = self.entries.pop_front().expect("nonempty full mask cache");
            self.bytes -= oldest.bytes();
        }
        self.entries.try_reserve(1).map_err(|_| PaintError::Limit)?;
        self.entries.push_back(entry);
        self.bytes += cost;
        Ok(&self.entries.back().expect("inserted mask").mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mask(bytes: usize) -> Result<Mask, PaintError> {
        Ok(Mask {
            left: 0,
            top: 0,
            width: bytes,
            height: 1,
            alpha: vec![0; bytes],
            advance: 1.,
        })
    }

    #[test]
    fn warm_hits_preserve_ink_until_slot_eviction() {
        let mut cache = Masks::default();
        for i in 0..=MAX_RUNS {
            cache.get(0, 12., &i.to_string(), || mask(0)).unwrap();
            assert_eq!(cache.entries.len(), (i + 1).min(MAX_RUNS));
        }
        assert!(
            cache
                .get(0, 12., "1", || Err(PaintError::Cancelled))
                .is_ok()
        );
        assert_eq!(
            cache.get(0, 12., "0", || Err(PaintError::Cancelled)),
            Err(PaintError::Cancelled)
        );
    }

    #[test]
    fn text_and_coverage_share_the_byte_budget() {
        let mut cache = Masks::default();
        for i in 0..4 {
            cache.get(i, 15., "a", || mask(MAX_BYTES / 4 - 1)).unwrap();
        }
        assert_eq!(cache.bytes, MAX_BYTES);
        cache.get(5, 15., "b", || mask(0)).unwrap();
        assert_eq!(cache.entries.front().unwrap().face, 1);
        assert_eq!(cache.bytes, 3 * MAX_BYTES / 4 + 1);
    }
}
