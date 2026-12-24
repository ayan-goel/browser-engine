use super::*;
use spacing::Strut;

impl<'a> Lines<'a> {
    pub(super) fn preserved(
        &mut self,
        mut text: &str,
        style: Inline<'a>,
        mode: WhiteSpace,
        flow: &mut Flow<'_>,
    ) {
        // A plain pre line can stay in one allocation. Scan it only when
        // tabs need positioning or a preceding separator could break.
        if !mode.wraps() && self.trailing.is_none() && !text.contains('\t') {
            self.append(text, style, mode, flow);
            return;
        }
        // Group equal separators before measuring. A preserved sequence can
        // extend across inline edges, so only later content takes the break.
        while !text.is_empty() {
            let word = text.trim_start_matches([' ', '\t']);
            if word.len() == text.len() {
                let end = text.find([' ', '\t']).unwrap_or(text.len());
                self.append(&text[..end], style, mode, flow);
                text = &text[end..];
                continue;
            }
            let mut spaces = &text[..text.len() - word.len()];
            while !spaces.is_empty() {
                let tabs = spaces.starts_with('\t');
                let end = spaces
                    .find(if tabs { ' ' } else { '\t' })
                    .unwrap_or(spaces.len());
                self.separators(&spaces[..end], tabs, style, mode, flow);
                spaces = &spaces[end..];
            }
            text = word;
        }
    }

    fn separators(
        &mut self,
        mut spaces: &str,
        tabs: bool,
        style: Inline<'a>,
        mode: WhiteSpace,
        flow: &mut Flow<'_>,
    ) {
        let mut first = true;
        while !spaces.is_empty() {
            self.prepare(flow, Next::PreservedSpace);
            let count = if mode != WhiteSpace::BreakSpaces {
                spaces.len()
            } else if first || spaces.len() == 1 {
                // The first advance belongs to the preceding word, which
                // may itself wrap. The last can still acquire closing edges.
                1
            } else {
                // Equal separators after the first have a constant stride
                // in the pinned fonts. Batch those that fit, avoiding a
                // quadratic scan of every prefix. Always try at least one.
                let step = if tabs {
                    tab_grid(self.strut(), style.font, flow.measure).2
                } else {
                    style.measure(" ", flow.measure)
                };
                // Negative tracking can cancel the stride. Every remaining
                // separator then fits, so the batch still ends the run.
                let fit = if step > 0. {
                    ((flow.line_width() - self.width) / step) as usize
                } else {
                    spaces.len()
                };
                fit.clamp(1, spaces.len() - 1)
            };
            if tabs {
                // Blank glyphs retain link, focus and underline geometry
                // without painting the missing-glyph fallback for U+0009.
                self.word.push(Span {
                    part: Part::Tabs(" ".repeat(count), style),
                    width: 0.,
                });
            } else {
                self.insert_text(self.word.len(), &spaces[..count], style);
            }
            self.pending_hang = if mode == WhiteSpace::PreWrap {
                self.pending_hang + count
            } else {
                0
            };
            self.trailing = mode.wraps().then_some(mode);
            self.record_content(mode.wraps());
            spaces = &spaces[count..];
            first = false;
        }
    }
}

fn tab_grid(block: Strut, inline: Font, measure: Measure<'_>) -> (f64, f64, f64) {
    let step = (8. * (measure(" ", block.font) + block.extra)).max(0.);
    let minimum = measure("0", inline) / 2.;
    let stride = if step < minimum { 2. * step } else { step };
    (step, minimum, stride)
}

impl Span<'_> {
    pub(super) fn position_tabs(&mut self, x: f64, block: Strut, measure: Measure<'_>) {
        let Part::Tabs(blanks, style) = &self.part else {
            return;
        };
        // The stop determines geometry, but the painter still receives one
        // blank per tab. Keep its run budget effective even offscreen.
        if !measure(blanks, style.font).is_finite() {
            self.width = f64::INFINITY;
            return;
        }
        let (step, minimum, stride) = tab_grid(block, style.font, measure);
        if step == 0. {
            self.width = 0.;
            return;
        }
        // A candidate and its fresh-line fallback can start at different
        // offsets. Skip the nearest stop when it is less than half a ch away.
        let mut distance = step - x.rem_euclid(step);
        if distance < minimum {
            distance += step;
        }
        self.width = distance + (blanks.len() - 1) as f64 * stride;
    }
}

// Count only spaces and tabs owned by pre-wrap. Equal paint styles may
// have joined them to non-hanging spaces from another whitespace mode.
pub(super) fn fit_width(
    mut width: f64,
    spans: &[Span<'_>],
    measure: Measure<'_>,
    mut count: usize,
) -> f64 {
    for span in spans.iter().rev() {
        if count == 0 {
            break;
        }
        match &span.part {
            Part::Start(_) | Part::End | Part::Indent | Part::Origin { .. } => continue,
            Part::Ruby(_) | Part::Atomic(_) | Part::Image(_) | Part::Marker(..) => break,
            Part::Tabs(blanks, _) => {
                count = count.saturating_sub(blanks.len());
                width -= span.width;
            }
            Part::Text(text, style) => {
                let spaces = text.len() - text.trim_end_matches(' ').len();
                let removed = spaces.min(count);
                let prefix = &text[..text.len() - removed];
                count -= removed;
                if prefix.len() == text.len() {
                    break;
                }
                width -= span.width;
                if !prefix.is_empty() {
                    width += style.measure(prefix, measure);
                    break;
                }
            }
        }
    }
    width
}
