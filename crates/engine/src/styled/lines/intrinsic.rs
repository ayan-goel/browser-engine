use super::*;

impl Lines<'_> {
    pub(in crate::styled) fn atomic(
        &mut self,
        metrics: atomic::Metrics,
        width: f64,
        wraps: bool,
        flow: &mut Flow<'_>,
    ) {
        self.prepare(flow, Next::Image);
        self.word.push(Span {
            part: Part::Atomic(metrics),
            width,
        });
        self.record_content(wraps);
    }

    pub(super) fn measure_group(
        &mut self,
        probe: &mut atomic::Probe,
        measure: Measure<'_>,
        hanging: bool,
    ) {
        // Reuse actual break groups for both bounds. A soft separator
        // contributes only to the unwrapped line. Tabs depend on its pen.
        if let Some(space) = self.separator.take()
            && probe.started
        {
            probe.line += measure(" ", space.style.font);
        }
        let mut minimum = 0.;
        for span in &mut self.word {
            span.measure(measure);
            span.position_tabs(minimum, self.block_font, measure);
            minimum += match span.part {
                Part::Atomic(metrics) => metrics.minimum,
                _ => span.width,
            };
        }
        if hanging {
            minimum = preserved::fit_width(minimum, &self.word, measure);
        }
        probe.widths.minimum = probe.widths.minimum.max(minimum);
        for mut span in self.word.drain(..) {
            span.position_tabs(probe.line, self.block_font, measure);
            probe.line += span.width;
        }
        probe.started = true;
    }
}
