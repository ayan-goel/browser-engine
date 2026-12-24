use super::*;

impl<'a> Lines<'a> {
    fn start_line(&mut self, flow: &mut Flow<'_>, mut width: f64, hanging: usize) {
        // The ordinary separator already won. Only an overflow on the
        // fresh line can use emergency breaks. Preserve nonfinite geometry
        // so an invalid whole run still fails replay, even offscreen.
        if width.is_finite()
            && width > flow.line_width()
            && !matches!(self.table_probe, Some(table::Probe::Max))
            && self.wrap_overflow(flow, width, hanging)
        {
            return;
        }
        if flow.floats.is_some() {
            // Tabs use the containing block origin, even when an exclusion
            // displaces the first word or the group moves to another band.
            let strut = self.strut();
            let mut offset = flow.line_offset();
            loop {
                width = 0.;
                for span in &mut self.word {
                    span.position_tabs(offset + width, strut, flow.measure);
                    width += span.width;
                }
                let fit = if hanging > 0 {
                    preserved::fit_width(width, &self.word, flow.measure, hanging)
                } else {
                    width
                };
                flow.fit_first(fit);
                let next = flow.line_offset();
                if next == offset || !next.is_finite() {
                    break;
                }
                offset = next;
            }
        }
        self.line_hang = hanging;
        self.width = width;
        self.line.append(&mut self.word);
    }

    pub(super) fn commit_word(&mut self, flow: &mut Flow<'_>) {
        if self.word.is_empty() {
            return;
        }
        // Measure each complete span once before testing the group. Measuring
        // every prefix of a long nowrap sequence would be quadratic.
        self.trailing = None;
        let hanging = std::mem::take(&mut self.pending_hang);
        if self.indents {
            self.indent_first(flow);
        }
        if let Some(probe) = &mut flow.atomic.probe {
            self.measure_group(probe, flow.measure, hanging);
            return;
        }
        let strut = self.strut();
        let mut standalone = 0.;
        for span in &mut self.word {
            span.measure(flow.measure);
            span.position_tabs(standalone, strut, flow.measure);
            standalone += span.width;
        }
        let space = self.separator.take();
        if self.line.is_empty() {
            // After a forced break, trailing markers alone must neither
            // create an anonymous line nor preserve a leading space.
            if self
                .word
                .iter()
                .all(|s| matches!(s.part, Part::End) && s.width == 0.)
            {
                self.active.truncate(self.active.len() - self.word.len());
                self.word.clear();
                return;
            }
            self.start_line(flow, standalone, hanging);
            return;
        }
        // A joined advance can differ from its parts. Preserve the original
        // tail until the whole word, including its last edge, fits.
        let split = self.line.len() - space.as_ref().map_or(0, |s| s.closings);
        let first = split.saturating_sub(1);
        let openings = space.as_ref().map_or(0, |s| s.openings);
        let added = space.map(|s| {
            let mut span = Span::pending(" ", s.style);
            span.measure(flow.measure);
            span
        });
        let offset = flow.line_offset();
        let mut candidate = self.width - self.line[first..].iter().map(|s| s.width).sum::<f64>();
        let mut tail: Option<Span<'a>> = None;
        let mut merged = Vec::new();
        for span in self.line[first..split]
            .iter()
            .chain(&self.word[..openings])
            .chain(&added)
            .chain(&self.line[split..])
            .chain(&self.word[openings..])
        {
            if let Some(last) = tail.as_mut()
                && let Part::Text(text, style) = &span.part
            {
                let previous = last.width;
                if last.append(text, *style) {
                    last.measure(flow.measure);
                    candidate += last.width - previous;
                    continue;
                }
            }
            let mut next = span.clone();
            next.position_tabs(offset + candidate, strut, flow.measure);
            candidate += next.width;
            if let Some(last) = tail.replace(next) {
                merged.push(last);
            }
        }
        merged.extend(tail);
        // Measurement can return infinity for over-budget runs. Preserve the
        // invalid run for replay refusal without merging the next word into it.
        let available = flow.line_width();
        let max_content = matches!(self.table_probe, Some(table::Probe::Max));
        let fit = if !max_content && hanging > 0 && candidate > available {
            // Joined runs can span two modes. A pre-wrap suffix cannot
            // hang a break-spaces advance already committed to this line
            // or remove padding that came after it.
            let minimum = self
                .word
                .iter()
                .fold(self.width, |x, span| match span.part {
                    Part::Start(_) | Part::End => x + span.width,
                    _ => x,
                });
            preserved::fit_width(candidate, &merged, flow.measure, hanging).max(minimum)
        } else {
            candidate
        };
        if !candidate.is_finite() || !max_content && fit > available {
            self.flush(flow, None, self.line_hang);
            self.start_line(flow, standalone, hanging);
        } else {
            self.line.truncate(first);
            self.line.extend(merged);
            self.line_hang = hanging;
            self.width = candidate;
            self.word.clear();
        }
    }
}
