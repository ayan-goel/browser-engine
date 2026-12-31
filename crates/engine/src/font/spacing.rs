//! Added advances between positioned clusters, independent of kerning.
use super::{Run, is_mark};

/// Signed pixels after every cluster and after every word separator.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spacing {
    pub letter: f64,
    pub word: f64,
}

// CSS Text ignores zero-width format characters for tracking. This is the
// subset of Cf that can appear between horizontal Latin letters.
fn invisible(ch: char) -> bool {
    matches!(ch, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
        | '\u{2060}'..='\u{2069}' | '\u{feff}')
}

impl Spacing {
    pub fn scaled(self, factor: f64) -> Self {
        Self {
            letter: self.letter * factor,
            word: self.word * factor,
        }
    }

    fn after(self, index: usize, ch: char) -> f64 {
        // INVARIANT: A mark shares its base's cluster in the shaper. Only
        // a leading mark, which has no base, advances by itself.
        if is_mark(ch) && index > 0 {
            return 0.;
        }
        let word = if matches!(ch, ' ' | '\u{a0}') {
            self.word
        } else {
            0.
        };
        let letter = if invisible(ch) { 0. } else { self.letter };
        letter + word
    }

    /// Include the final cluster so adjacent runs join without a lookahead.
    pub fn extra(self, text: &str) -> f64 {
        text.char_indices().map(|(i, ch)| self.after(i, ch)).sum()
    }

    pub(super) fn apply(self, text: &str, run: &mut Run) {
        // Kerning has already moved the pens. CSS only suppresses optional
        // ligatures under tracking, and this shaper never forms one.
        let mut input = text.char_indices().peekable();
        let mut shift = 0.;
        for glyph in &mut run.glyphs {
            while let Some((i, ch)) = input.next_if(|&(i, _)| i < glyph.cluster) {
                shift += self.after(i, ch);
            }
            glyph.x += shift;
        }
        run.advance += self.extra(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::Font;

    #[test]
    fn spacing_moves_whole_clusters_and_keeps_kerning() {
        let font = Font::bundled().unwrap();
        let text = "AV q\u{301}\u{302}\u{200b}x";
        let plain = font.shape(text, 20.).unwrap();
        let mut run = font.shape(text, 20.).unwrap();
        let spacing = Spacing {
            letter: 3.,
            word: 7.,
        };
        spacing.apply(text, &mut run);
        let shifts: Vec<_> = run
            .glyphs
            .iter()
            .zip(&plain.glyphs)
            .map(|(a, b)| (a.x - b.x).round())
            .collect();
        // The two marks keep the q's origin. The format character has no
        // glyph to move, but still separates two clusters.
        assert_eq!(shifts, [0., 3., 6., 16., 16., 16., 19.]);
        assert!((run.advance - plain.advance - 22.).abs() < 1e-9);
        let separate = font.measure("A", 20.).unwrap() + font.measure("V", 20.).unwrap();
        assert!(font.measure("AV", 20.).unwrap() < separate);
        assert_eq!(spacing.extra("\u{301}"), 3.);
    }
}
