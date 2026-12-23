use super::*;
use crate::{css::OverflowWrap, font::is_mark};

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Cut {
    pub span: usize,
    pub byte: usize,
}

impl Cut {
    pub fn end(spans: &[Span<'_>]) -> Self {
        Self {
            span: spans.len(),
            byte: 0,
        }
    }
}

// Cursor copies bookmark a search without retaining an index per scalar.
// Closing edges stay with the preceding cluster. An opening edge and its
// anchor travel with the first character of the new fragment.
pub(super) fn cuts<'s>(
    spans: &'s [Span<'_>],
    intrinsic: bool,
) -> impl Iterator<Item = Cut> + Clone + 's {
    let mut before = false;
    let mut opening = None;
    let mut cursor = Cut::default();
    std::iter::from_fn(move || {
        while let Some(span) = spans.get(cursor.span) {
            match &span.part {
                Part::Start(_) => {
                    opening.get_or_insert(cursor);
                }
                Part::End | Part::Origin { .. } => {}
                Part::Text(text, style) => {
                    let allowed = match style.wrap {
                        OverflowWrap::Normal => false,
                        OverflowWrap::Anywhere => true,
                        OverflowWrap::BreakWord => !intrinsic,
                    };
                    if allowed {
                        while let Some(ch) = text[cursor.byte..].chars().next() {
                            let cut = opening.take().unwrap_or(cursor);
                            cursor.byte += ch.len_utf8();
                            // Preserved spaces and tabs keep their ordinary
                            // opportunities, including the hanging suffix.
                            let word = ch != ' ';
                            let split = before && word && !is_mark(ch);
                            before = word;
                            if split {
                                return Some(cut);
                            }
                        }
                    } else {
                        before = false;
                        opening = None;
                    }
                }
                _ => {
                    before = false;
                    opening = None;
                }
            }
            cursor.span += 1;
            cursor.byte = 0;
        }
        None
    })
}

// Double the number of clusters probed from the last accepted boundary,
// then halve the failing step. Each trial measures the exact line prefix
// for kerning. Never start with the whole remaining suffix on narrow lines.
pub(super) fn fitting(
    breaks: &mut (impl Iterator<Item = Cut> + Clone),
    fits: impl Fn(Cut) -> bool,
) -> Cut {
    // Even an oversized cluster must advance at zero available width.
    let mut accepted = breaks.next().expect("every group includes its end");
    let mut step = 1;
    let mut growing = true;
    loop {
        let mut trial = breaks.clone();
        if let Some(end) = trial.nth(step - 1)
            && fits(end)
        {
            accepted = end;
            *breaks = trial;
            if growing {
                step *= 2;
                continue;
            }
        } else {
            growing = false;
        }
        if step == 1 {
            return accepted;
        }
        step /= 2;
    }
}
