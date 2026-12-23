use super::*;

impl Lines<'_> {
    pub(in crate::styled) fn for_font(block_font: Font) -> Self {
        Self {
            block_font,
            ..Self::default()
        }
    }

    pub(super) fn preserved(
        &mut self,
        mut text: &str,
        style: Inline,
        mode: WhiteSpace,
        flow: &mut Flow<'_>,
    ) {
        // A plain pre line can stay in one allocation. Scan it only when
        // tabs need positioning or a preceding pre-wrap space could break.
        if !mode.wraps() && !self.hanging && !text.contains('\t') {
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
                self.prepare(flow, Next::PreservedSpace);
                let tabs = spaces.starts_with('\t');
                let end = spaces
                    .find(if tabs { ' ' } else { '\t' })
                    .unwrap_or(spaces.len());
                if tabs {
                    // Blank glyphs retain link, focus and underline geometry
                    // without painting the missing-glyph fallback for U+0009.
                    self.word.push(Span {
                        part: Part::Tabs(" ".repeat(end), style),
                        width: 0.,
                    });
                } else {
                    self.insert_text(self.word.len(), &spaces[..end], style);
                }
                self.hanging = mode.wraps();
                self.record_content(mode.wraps());
                spaces = &spaces[end..];
            }
            text = word;
        }
    }
}

impl Span<'_> {
    pub(super) fn position_tabs(&mut self, x: f64, block_font: Font, measure: Measure<'_>) {
        let Part::Tabs(blanks, style) = &self.part else {
            return;
        };
        // The stop determines geometry, but the painter still receives one
        // blank per tab. Keep its run budget effective even offscreen.
        if !measure(blanks, style.font).is_finite() {
            self.width = f64::INFINITY;
            return;
        }
        let step = 8. * measure(" ", block_font);
        if step == 0. {
            self.width = 0.;
            return;
        }
        // A candidate and its fresh-line fallback can start at different
        // offsets. Skip the nearest stop when it is less than half a ch away.
        let minimum = measure("0", style.font) / 2.;
        let mut distance = step - x.rem_euclid(step);
        if distance < minimum {
            distance += step;
        }
        let stride = if step < minimum { 2. * step } else { step };
        self.width = distance + (blanks.len() - 1) as f64 * stride;
    }
}

// Both unconditional and conditional hanging exclude trailing advances
// from fit. The start-aligned scene still needs them for decoration and hits.
pub(super) fn fit_width(mut width: f64, spans: &[Span<'_>], measure: Measure<'_>) -> f64 {
    for span in spans.iter().rev() {
        match &span.part {
            Part::Start(_) | Part::End => continue,
            Part::Image(_) | Part::Marker(..) => break,
            Part::Tabs(..) => width -= span.width,
            Part::Text(text, style) => {
                let prefix = text.trim_end_matches(' ');
                if prefix.len() == text.len() {
                    break;
                }
                width -= span.width;
                if !prefix.is_empty() {
                    width += measure(prefix, style.font);
                    break;
                }
            }
        }
    }
    width
}
