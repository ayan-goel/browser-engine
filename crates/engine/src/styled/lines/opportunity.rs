//! Places inside a word where a line may break, from the classes of Unicode
//! line breaking that Latin text meets: hyphens, dashes and a few marks.
use super::*;

const SOFT_HYPHEN: char = '\u{ad}';
const ZERO_WIDTH_SPACE: char = '\u{200b}';

/// Whether a scan for breaks could change any word of this text. Most text
/// stops here, so it pays for one pass over its bytes.
pub(super) fn possible(text: &str) -> bool {
    text.bytes()
        .any(|byte| matches!(byte, b'-' | b'?') || !byte.is_ascii())
}

/// Whether a line may break before `next`.
fn breaks(before: Option<char>, last: char, next: char) -> bool {
    let word = |c: char| c.is_alphanumeric() || matches!(c, '(' | '"' | '“' | '‘');
    match last {
        // A sign stays with its number, and an option keeps no lone dash.
        '-' if next.is_ascii_digit() => before.is_some_and(char::is_alphanumeric),
        '-' => next == '-' || word(next),
        // A dash that opens a word belongs to it.
        '‐' | '–' => before.is_some() && word(next),
        '—' => next != '—',
        '?' | '…' => word(next),
        ZERO_WIDTH_SPACE => true,
        _ => next == '—' && last.is_alphanumeric(),
    }
}

impl<'a> Lines<'a> {
    /// Let the line break here without any space.
    pub fn opportunity(&mut self, flow: &mut Flow<'_>) {
        self.prepare(flow, Next::Edge);
        self.commit_word(flow);
    }

    /// Append a word whose parts may land on different lines. Marks that
    /// only suggest a break have no glyph and leave the text.
    #[inline(never)]
    pub(super) fn parts(
        &mut self,
        word: &str,
        style: Inline<'a>,
        mode: WhiteSpace,
        flow: &mut Flow<'_>,
    ) {
        let hidden = |c: char| matches!(c, SOFT_HYPHEN | ZERO_WIDTH_SPACE);
        let (mut before, mut last) = (None, None);
        let mut start = 0;
        for (at, next) in word.char_indices() {
            let broken = mode.wraps() && last.is_some_and(|last| breaks(before, last, next));
            if broken || hidden(next) {
                self.append(&word[start..at], style, mode, flow);
                start = at;
            }
            if hidden(next) {
                start += next.len_utf8();
            }
            if broken {
                self.commit_word(flow);
            }
            before = last.replace(next);
        }
        self.append(&word[start..], style, mode, flow);
    }
}
