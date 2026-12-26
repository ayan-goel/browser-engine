//! Rendered text derived from an unchanged source run.
use super::{Font, Lines, Run};
use crate::font::{MAX_SCALARS, Spacing, is_mark};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Case {
    #[default]
    None,
    Upper,
    Lower,
    Capitalize,
}

/// Keep the source in the run for copying, search and accessibility. Every
/// consumer derives the same rendered text and advance from this value.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Effect {
    pub spacing: Spacing,
    pub case: Case,
    /// The preceding run ended inside a word, so its next letter is not first.
    pub inside: bool,
    /// The characters come from a style rule, not from the document. Search,
    /// selection, copying and link names skip them. They still paint and
    /// reach accessibility as text.
    pub generated: bool,
    /// Lines along the run, other than a plain underline.
    pub lines: Lines,
}

// Keep dumps of authored text comparable with revisions before the mark.
impl std::fmt::Debug for Effect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("Effect");
        s.field("spacing", &self.spacing)
            .field("case", &self.case)
            .field("inside", &self.inside);
        if self.generated {
            s.field("generated", &true);
        }
        if self.lines != Lines::NONE {
            s.field("lines", &self.lines);
        }
        s.finish()
    }
}

// Apostrophes, full stops and connectors join letters under UAX 29. They
// retain the current state, including before the first letter of a word.
fn joins(ch: char) -> bool {
    matches!(ch, '\'' | '’' | '.' | '_' | '\u{ad}') || is_mark(ch)
}

/// Whether text ends inside a word. None means only joining characters.
pub(crate) fn ends_inside(text: &str) -> Option<bool> {
    text.chars()
        .rev()
        .find(|&ch| !joins(ch))
        .map(char::is_alphanumeric)
}

// The standard library has no titlecase mapping. Uppercase one scalar,
// then lower its expansion after the first capital, so ß becomes Ss.
fn title(ch: char) -> impl Iterator<Item = char> {
    let mut capital = false;
    ch.to_uppercase().map(move |c| {
        let lower = c.to_lowercase();
        let next = if capital && lower.len() == 1 {
            lower.last().unwrap_or(c)
        } else {
            c
        };
        capital |= c.is_uppercase();
        next
    })
}

impl Effect {
    /// Map scalars left to right. The rendering of a source prefix is always
    /// a prefix of the whole rendering, so no offset table can go stale.
    pub fn render<'s>(&self, source: &'s str) -> Cow<'s, str> {
        if self.case == Case::None {
            return Cow::Borrowed(source);
        }
        let mut out = String::with_capacity(source.len().min(MAX_SCALARS));
        // INVARIANT: Stop within one expansion of the font's scalar limit.
        // The excess makes measurement and paint reject the run without
        // expanding the rest of a long source on every line candidate.
        let mut count = 0;
        let mut push = |ch| {
            out.push(ch);
            count += 1;
            count <= MAX_SCALARS
        };
        let mut inside = self.inside;
        for ch in source.chars() {
            let more = match self.case {
                Case::Upper => ch.to_uppercase().fold(true, |_, c| push(c)),
                Case::Lower => ch.to_lowercase().fold(true, |_, c| push(c)),
                Case::Capitalize if !inside && ch.is_alphanumeric() => {
                    title(ch).fold(true, |_, c| push(c))
                }
                _ => push(ch),
            };
            if !more {
                break;
            }
            if !joins(ch) {
                inside = ch.is_alphanumeric();
            }
        }
        Cow::Owned(out)
    }

    pub fn measure(&self, source: &str, font: Font, measure: &dyn Fn(&str, Font) -> f64) -> f64 {
        let text = self.render(source);
        let advance = measure(&text, font);
        // A refused run stays refused. Skip its unbounded suffix.
        if self.spacing == Spacing::default() || !advance.is_finite() {
            return advance;
        }
        let total = advance + self.spacing.extra(&text);
        // Strong negative tracking can walk the pen behind the origin. An
        // inverted box would fail projection, so retain an empty one.
        if total.is_finite() {
            total.max(0.)
        } else {
            f64::INFINITY
        }
    }
}

impl Run {
    /// The characters to paint. `text` always retains the source.
    pub fn rendered(&self) -> Cow<'_, str> {
        match &self.effect {
            Some(effect) => effect.render(&self.text),
            None => Cow::Borrowed(&self.text),
        }
    }

    /// Whether the document itself lacks this text.
    pub fn generated(&self) -> bool {
        self.effect.as_ref().is_some_and(|e| e.generated)
    }

    /// Advance before a byte offset on a scalar boundary in the source.
    pub fn prefix(&self, end: usize, measure: &dyn Fn(&str, Font) -> f64) -> f64 {
        let text = &self.text[..end];
        match &self.effect {
            Some(effect) => effect.measure(text, self.font, measure),
            None => measure(text, self.font),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(case: Case, inside: bool, text: &str) -> String {
        let effect = Effect {
            case,
            inside,
            ..Effect::default()
        };
        // Every source boundary must map to a boundary in the rendering.
        let whole = effect.render(text).into_owned();
        for (i, _) in text.char_indices() {
            assert!(whole.starts_with(&*effect.render(&text[..i])));
        }
        whole
    }

    #[test]
    fn case_expansions_follow_source_scalars() {
        use Case::*;
        for (case, inside, source, expected) in [
            (None, false, "aB ß", "aB ß"),
            (Upper, false, "ß ŉ ﬃ ü", "SS \u{2bc}N FFI Ü"),
            (Lower, false, "ÅB İ", "åb i\u{307}"),
            (Capitalize, false, "ßa ŉa ﬃb", "Ssa \u{2bc}Na Ffib"),
            (
                Capitalize,
                false,
                "'tis e.g. 1st x_y a-b",
                "'Tis E.g. 1st X_y A-B",
            ),
            (Capitalize, true, "'s own", "'s Own"),
        ] {
            assert_eq!(render(case, inside, source), expected, "{source}");
        }
        assert_eq!(ends_inside("a’"), Some(true));
        assert_eq!(ends_inside("a. "), Some(false));
        assert_eq!(ends_inside("'"), Option::None);
    }

    #[test]
    fn expansion_stops_just_past_the_run_limit() {
        for (n, expected) in [(2048, 4096), (2049, 4098), (1 << 20, 4098)] {
            let effect = Effect {
                case: Case::Upper,
                ..Effect::default()
            };
            assert_eq!(effect.render(&"ß".repeat(n)).len(), expected);
        }
    }
}
