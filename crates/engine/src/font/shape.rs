use super::{Font, FontError::*, Glyph, Result, Run, sfnt::unsigned};

pub(super) const MAX_SCALARS: usize = 4096;

impl Font<'_> {
    pub fn measure(&self, text: &str, px: f64) -> Result<f64> {
        // Repeated wrap candidates share many glyphs. Sum cached design
        // units exactly and scale once, just like the shaping path.
        if text.len() <= MAX_SCALARS
            && let Some(units) = self.ascii.measure(self, text)
        {
            return Ok(units as f64 * self.scale(px)?);
        }
        self.position(text, px, |_| {})
    }

    pub fn shape(&self, text: &str, px: f64) -> Result<Run> {
        let mut glyphs = Vec::new();
        let advance = self.position(text, px, |glyph| glyphs.push(glyph))?;
        Ok(Run { glyphs, advance })
    }

    pub(super) fn glyph(&self, ch: char) -> Result<u16> {
        let id = self.cmap.lookup(ch)?;
        if id >= self.count {
            return Err(Malformed);
        }
        Ok(id)
    }

    pub(super) fn advance(&self, id: u16) -> Result<u16> {
        let metric = id.min(self.long_metrics - 1);
        unsigned(self.horizontal, 4 * metric as usize)
    }

    fn fallback(&self) -> Result<u16> {
        // Liberation Serif has an empty .notdef glyph. Prefer visible ink
        // while retaining the original cluster for selection.
        for ch in ['\u{fffd}', '□', '?'] {
            let id = self.glyph(ch)?;
            if id != 0 {
                return Ok(id);
            }
        }
        Ok(0)
    }

    pub(super) fn kern(&self, left: u16, right: u16) -> i16 {
        let target = (u32::from(left) << 16) | u32::from(right);
        let (mut low, mut high) = (0, self.pairs.len() / 6);
        while low < high {
            let i = (low + high) / 2;
            let pair = &self.pairs[6 * i..][..6];
            let key = u32::from_be_bytes([pair[0], pair[1], pair[2], pair[3]]);
            match key.cmp(&target) {
                std::cmp::Ordering::Less => low = i + 1,
                std::cmp::Ordering::Greater => high = i,
                std::cmp::Ordering::Equal => return i16::from_be_bytes([pair[4], pair[5]]),
            }
        }
        0
    }

    pub(super) fn position(&self, text: &str, px: f64, mut emit: impl FnMut(Glyph)) -> Result<f64> {
        let scale = self.scale(px)?;
        // Count before composing pairs so arbitrary strings cannot bypass
        // the per-run allocation and lookup budget.
        if text.chars().nth(MAX_SCALARS).is_some() {
            return Err(Limit);
        }
        let mut input = text.char_indices().peekable();
        let mut previous = None;
        let mut cluster = 0;
        let mut pen = 0.;
        let mut center = 0.;
        while let Some((index, ch)) = input.next() {
            let mut id = self.glyph(ch)?;
            if let Some(composed) = input.peek().and_then(|&(_, mark)| compose(ch, mark)) {
                let candidate = self.glyph(composed)?;
                if candidate != 0 {
                    id = candidate;
                    input.next();
                }
            }
            if id == 0 {
                id = self.fallback()?;
            }
            // Center remaining marks on the base advance without moving
            // the pen. Stacking and precise anchor placement require GPOS.
            if previous.is_some() && ('\u{300}'..='\u{36f}').contains(&ch) {
                emit(Glyph {
                    id,
                    cluster,
                    x: (center - self.outlines.mark_center(id)?) * scale,
                });
                continue;
            }
            cluster = index;
            if let Some(left) = previous {
                pen += f64::from(self.kern(left, id));
            }
            emit(Glyph {
                id,
                cluster,
                x: pen * scale,
            });
            let advance = f64::from(self.advance(id)?);
            center = pen + advance * 0.5;
            pen += advance;
            previous = Some(id);
        }
        Ok(pen * scale)
    }
}

// Limit composition to the Latin-1 repertoire. Keep the original scalars
// when the face has no precomposed mapping.
fn compose(base: char, mark: char) -> Option<char> {
    let (bases, forms) = match mark {
        '\u{300}' => ("AEIOUaeiou", "ÀÈÌÒÙàèìòù"),
        '\u{301}' => ("AEIOUYaeiouy", "ÁÉÍÓÚÝáéíóúý"),
        '\u{302}' => ("AEIOUaeiou", "ÂÊÎÔÛâêîôû"),
        '\u{303}' => ("ANOano", "ÃÑÕãñõ"),
        '\u{308}' => ("AEIOUaeiouy", "ÄËÏÖÜäëïöüÿ"),
        '\u{30a}' => ("Aa", "Åå"),
        '\u{327}' => ("Cc", "Çç"),
        _ => return None,
    };
    forms.chars().nth(bases.find(base)?)
}
