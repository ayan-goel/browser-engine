//! Used values that layout reads from the shared style.
use super::*;

impl Computed {
    pub(super) fn text_style(&self) -> Option<&TextStyle> {
        self.effects()?.text.as_deref()
    }

    /// Used pixels. The keyword normal computes to zero.
    pub fn letter_spacing(&self) -> f64 {
        self.text_style().map_or(0., |t| t.effect.spacing.letter)
    }

    pub fn word_spacing(&self) -> f64 {
        self.text_style().map_or(0., |t| t.effect.spacing.word)
    }

    pub fn text_transform(&self) -> Case {
        self.text_style().map_or(Case::None, |t| t.effect.case)
    }

    pub fn text_indent(&self) -> Length {
        self.text_style().map_or(INITIAL.indent, |t| t.indent)
    }

    /// Distance of an inline box's center below the center of its line.
    pub(crate) fn shift(&self) -> f64 {
        self.text_style().map_or(0., |t| t.shift)
    }

    /// The values that change how a run on a line is measured or placed.
    pub(crate) fn run_style(&self) -> Option<&TextStyle> {
        self.text_style()
            .filter(|t| t.shift != 0. || t.effect != INITIAL.effect)
    }

    /// None keeps ordinary runs on the direct measurement and paint path.
    pub(crate) fn text_effect(&self) -> Option<&Effect> {
        self.text_style()
            .map(|t| &t.effect)
            .filter(|effect| **effect != INITIAL.effect)
    }
}
