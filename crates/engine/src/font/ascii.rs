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
    previous: Option<(u16, Option<usize>)>,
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
            for pair in font.pairs.chunks_exact(6) {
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
    pub fn measure(&self, font: &Font<'_>, text: &str) -> Option<i64> {
        if !text.is_ascii() {
            return Some(self.extend(font, text, Pen::default())?.units);
        }
        let mut units = 0i64;
        let mut row = None;
        for byte in text.bytes() {
            let at = usize::from(byte.checked_sub(FIRST)?);
            let entry = self.entries.get(at)?.as_ref()?;
            units += i64::from(entry.advance);
            if let Some(start) = row {
                units += i64::from(self.pairs.get(start + at).copied().unwrap_or(0));
            }
            row = Some(at * COUNT);
        }
        Some(units)
    }

    pub(super) fn extend(&self, font: &Font<'_>, text: &str, mut pen: Pen) -> Option<Pen> {
        for ch in text.chars() {
            if ('\u{300}'..='\u{36f}').contains(&ch) {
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
