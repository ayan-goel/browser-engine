//! Resolved printable ASCII advances and kerning, built once per face.
use super::{Font, sfnt::unsigned};

const FIRST: u8 = b' ';
const LAST: u8 = b'~';
const COUNT: usize = (LAST - FIRST + 1) as usize;

#[derive(Clone, Copy)]
struct Entry {
    id: u16,
    advance: u16,
    slot: u8,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Pen {
    pub units: i64,
    pub previous: Option<(u16, Option<usize>)>,
}

#[derive(Default)]
pub(super) struct Ascii {
    /// Absent characters keep the ordinary lookup, including its errors
    /// and its replacement glyph.
    entries: Vec<Option<Entry>>,
    /// Adjustments between two printable characters, in rows by the left one.
    /// Empty for a face without pairs.
    pairs: Vec<i16>,
}

impl Ascii {
    pub fn new(font: &Font<'_>) -> Self {
        let entry = |byte: u8| {
            let id = font.glyph(byte.into()).ok().filter(|&id| id != 0)?;
            let advance = font.advance(id).ok()?;
            let slot = byte - FIRST;
            Some(Entry { id, advance, slot })
        };
        let mut ascii = Self {
            entries: (FIRST..=LAST).map(entry).collect(),
            pairs: Vec::new(),
        };
        if !font.pairs.is_empty() {
            let mut known: Vec<_> = ascii.entries.iter().flatten().copied().collect();
            known.sort_unstable_by_key(|entry| entry.id);
            let of = |id| {
                let start = known.partition_point(|entry| entry.id < id);
                known[start..]
                    .iter()
                    .take_while(move |entry| entry.id == id)
            };
            ascii.pairs = vec![0; COUNT * COUNT];
            for pair in font.pairs.as_chunks::<6>().0 {
                let (Ok(left), Ok(right)) = (unsigned(pair, 0), unsigned(pair, 2)) else {
                    continue;
                };
                for a in of(left) {
                    for b in of(right) {
                        // Take the search's answer even for a repeated pair,
                        // so both routes agree on any table.
                        ascii.pairs[usize::from(a.slot) * COUNT + usize::from(b.slot)] =
                            font.kern(left, right);
                    }
                }
            }
        }
        ascii
    }

    /// Use the original shaping path for missing glyphs and combining
    /// marks. A single accented letter must not invalidate the cache for
    /// all other pairs in a paragraph.
    #[inline]
    pub fn measure(&self, font: &Font<'_>, text: &str) -> Option<i64> {
        let mut units = 0i64;
        let mut previous: Option<usize> = None;
        for (i, byte) in text.bytes().enumerate() {
            // The table bounds check also rejects UTF-8 leads and controls
            // (bytes below space wrap beyond the last slot). Only printable
            // ASCII preceded this miss, so i is a scalar boundary.
            let at = usize::from(byte.wrapping_sub(FIRST));
            let Some(entry) = self.entries.get(at) else {
                let mut pen = Pen {
                    units,
                    previous: None,
                };
                if let Some(left) = previous {
                    pen.previous = Some((self.entries[left]?.id, Some(left)));
                }
                return Some(self.extend(font, &text[i..], pen)?.units);
            };
            let entry = entry.as_ref()?;
            units += i64::from(entry.advance);
            if let Some(left) = previous {
                units += i64::from(self.pairs.get(left * COUNT + at).copied().unwrap_or(0));
            }
            previous = Some(at);
        }
        Some(units)
    }

    pub(super) fn extend(&self, font: &Font<'_>, text: &str, mut pen: Pen) -> Option<Pen> {
        for ch in text.chars() {
            if super::shape::is_mark(ch) {
                return None;
            }
            let (id, advance, slot) = if ch.is_ascii() {
                let at = usize::from((ch as u8).checked_sub(FIRST)?);
                let entry = self.entries.get(at)?.as_ref()?;
                (entry.id, entry.advance, Some(at))
            } else {
                let id = font.glyph(ch).ok().filter(|&id| id != 0)?;
                (id, font.advance(id).ok()?, None)
            };
            if let Some((left, start)) = pen.previous {
                pen.units += i64::from(match (start, slot) {
                    (Some(a), Some(b)) => self.pairs.get(a * COUNT + b).copied().unwrap_or(0),
                    _ => font.kern(left, id),
                });
            }
            pen.units += i64::from(advance);
            pen.previous = Some((id, slot));
        }
        Some(pen)
    }
}
