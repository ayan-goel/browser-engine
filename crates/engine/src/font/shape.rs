use super::{Font, FontError::*, Glyph, Result, Run, ascii::Pen, sfnt::unsigned};

pub(crate) const MAX_SCALARS: usize = 4096;

pub(crate) fn is_mark(ch: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&ch)
}

impl Font<'_> {
    #[inline]
    pub fn measure(&self, text: &str, px: f64) -> Result<f64> {
        // Repeated wrap candidates share many glyphs. Sum cached design
        // units exactly and scale once, just like the shaping path.
        if text.len() <= MAX_SCALARS
            && let Some(units) = self.ascii().measure(self, text)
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

    fn position(&self, text: &str, px: f64, emit: impl FnMut(Glyph)) -> Result<f64> {
        let scale = self.scale(px)?;
        // Count before composing pairs so arbitrary strings cannot bypass
        // the per-run allocation and lookup budget.
        if text.chars().nth(MAX_SCALARS).is_some() {
            return Err(Limit);
        }
        let pen = self.position_from(text, scale, Pen::default(), emit)?;
        Ok(pen.units as f64 * scale)
    }

    // INVARIANT: Callers bound the whole run before entering. A nonempty
    // prefix is for width only and the suffix must start a new cluster.
    pub(super) fn position_from(
        &self,
        text: &str,
        scale: f64,
        start: Pen,
        mut emit: impl FnMut(Glyph),
    ) -> Result<Pen> {
        let mut input = text.char_indices().peekable();
        let mut previous = start.previous.map(|(id, _)| id);
        let mut cluster = 0;
        let mut pen = start.units;
        let mut center = 0.;
        while let Some((index, ch)) = input.next() {
            if invisible(ch) {
                continue;
            }
            // Icon fonts put their drawings here. Without that font a gap of
            // the usual size says less than a box would and disturbs less.
            if matches!(ch, '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..) && self.glyph(ch)? == 0 {
                pen += self.units as i64;
                previous = None;
                continue;
            }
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
            if previous.is_some() && is_mark(ch) {
                emit(Glyph {
                    id,
                    cluster,
                    x: (center - self.outlines.mark_center(id)?) * scale,
                });
                continue;
            }
            cluster = index;
            if let Some(left) = previous {
                pen += i64::from(self.kern(left, id));
            }
            emit(Glyph {
                id,
                cluster,
                x: pen as f64 * scale,
            });
            let advance = i64::from(self.advance(id)?);
            center = pen as f64 + advance as f64 * 0.5;
            pen += advance;
            previous = Some(id);
        }
        // A composed or substituted glyph may have no ASCII table slot.
        // Carry its actual ID for the next boundary kern.
        Ok(Pen {
            units: pen,
            previous: previous.map(|id| (id, None)),
        })
    }
}

/// Characters that only steer the text around them.
fn invisible(ch: char) -> bool {
    matches!(ch, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
        | '\u{2060}'..='\u{2064}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}')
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
