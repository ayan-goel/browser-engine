use super::*;
mod cuts;
use cuts::{Cut, cuts, fitting};

struct Group<'s, 'a> {
    spans: &'s [Span<'a>],
    measure: Measure<'s>,
    strut: spacing::Strut,
    hang: f64,
    intrinsic: bool,
}

impl<'s, 'a> Group<'s, 'a> {
    fn new(
        spans: &'s [Span<'a>],
        measure: Measure<'s>,
        strut: spacing::Strut,
        hanging: usize,
        width: f64,
        intrinsic: bool,
    ) -> Self {
        // No cut lies inside the hanging suffix. Deduct its original
        // advance only for fit, retaining the closing edges on that line.
        let hang = if hanging == 0 {
            0.
        } else {
            width - preserved::fit_width(width, spans, measure, hanging)
        };
        Self {
            spans,
            measure,
            strut,
            hang,
            intrinsic,
        }
    }

    // Probe borrowed slices without constructing speculative text runs.
    // Only the winning line owns new strings and keeps hanging advances.
    fn width(&self, start: Cut, end: Cut, output: Option<&mut Vec<Span<'a>>>, offset: f64) -> f64 {
        let mut output = output;
        let mut width = 0.;
        let limit = end.span + usize::from(end.byte > 0);
        for index in start.span..limit {
            let span = &self.spans[index];
            let mut advance = span.width;
            if let Part::Text(text, style) = &span.part {
                let left = if index == start.span { start.byte } else { 0 };
                let right = if index == end.span {
                    end.byte
                } else {
                    text.len()
                };
                let piece = &text[left..right];
                let style = if left > 0 {
                    style.after(&text[..left])
                } else {
                    *style
                };
                if piece.len() != text.len() {
                    advance = style.measure(piece, self.measure);
                }
                if let Some(line) = &mut output {
                    line.push(Span {
                        part: Part::Text(piece.to_owned(), style),
                        width: advance,
                    });
                }
            } else if let Some(line) = &mut output {
                let mut next = span.clone();
                next.position_tabs(offset + width, self.strut, self.measure);
                advance = next.width;
                line.push(next);
            } else if self.hang == 0. && matches!(span.part, Part::Tabs(..)) {
                // A counted tab can move to a different stop after a cut.
                // Hanging tabs instead cancel against the original suffix.
                let mut tab = span.clone();
                tab.position_tabs(offset + width, self.strut, self.measure);
                advance = tab.width;
            } else if self.intrinsic
                && let Part::Atomic(metrics) = span.part
            {
                advance = metrics.minimum;
            }
            width += advance;
        }
        if output.is_none() && end == Cut::end(self.spans) {
            width -= self.hang;
        }
        width
    }
}

pub(super) fn minimum(
    spans: &[Span<'_>],
    measure: Measure<'_>,
    strut: spacing::Strut,
    hanging: usize,
    width: f64,
) -> f64 {
    let group = Group::new(spans, measure, strut, hanging, width, true);
    let mut breaks = cuts(spans, true).peekable();
    if breaks.peek().is_none() {
        return width - group.hang;
    }
    let mut start = Cut::default();
    let mut widest = 0_f64;
    for end in breaks.chain([Cut::end(spans)]) {
        widest = widest.max(group.width(start, end, None, 0.));
        start = end;
    }
    widest
}

impl<'a> Lines<'a> {
    pub(super) fn wrap_overflow(
        &mut self,
        flow: &mut Flow<'_>,
        width: f64,
        hanging: usize,
    ) -> bool {
        let minimum = matches!(self.table_probe, Some(table::Probe::Min));
        if cuts(&self.word, minimum).next().is_none() {
            return false;
        }
        let mut spans = std::mem::take(&mut self.word);
        let group = Group::new(&spans, flow.measure, self.strut(), hanging, width, false);
        self.place_slices(flow, &group, minimum);
        // Leave the final slice open for an ordinary separator and word.
        self.line_hang = hanging;
        spans.clear();
        self.word = spans;
        true
    }

    fn place_slices(&mut self, flow: &mut Flow<'_>, group: &Group<'_, 'a>, minimum: bool) {
        let last = Cut::end(group.spans);
        let mut breaks = cuts(group.spans, minimum).chain([last]);
        let mut start = Cut::default();
        loop {
            if flow.floats.is_some() {
                // An exclusion can consume even the first cluster. Clear it
                // before choosing a prefix against the new line interval.
                let first = breaks.clone().next().expect("at least one cluster remains");
                flow.fit_first(group.width(start, first, None, flow.line_offset()));
            }
            let available = flow.line_width();
            let offset = flow.line_offset();
            let end = fitting(&mut breaks, |end| {
                group.width(start, end, None, offset) <= available
            });
            self.width = group.width(start, end, Some(&mut self.line), offset);
            if end == last {
                break;
            }
            self.flush(flow, None, 0);
            start = end;
        }
    }
}
