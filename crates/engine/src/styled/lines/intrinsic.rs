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
        hanging: usize,
    ) {
        // Reuse actual break groups for both bounds. A soft separator
        // contributes only to the unwrapped line. Tabs depend on its pen.
        if let Some(space) = self.separator.take()
            && probe.started
        {
            probe.line += space.style.measure(" ", measure);
        }
        let strut = self.strut();
        let mut minimum = 0.;
        for span in &mut self.word {
            span.measure(measure);
            span.position_tabs(minimum, strut, measure);
            minimum += match span.part {
                Part::Atomic(metrics) => metrics.minimum,
                Part::Image(image) => image.minimum(),
                _ => span.width,
            };
        }
        if minimum.is_finite() {
            minimum = emergency::minimum(&self.word, measure, strut, hanging, minimum);
        }
        probe.widths.minimum = probe.widths.minimum.max(minimum);
        for mut span in self.word.drain(..) {
            span.position_tabs(probe.line, strut, measure);
            probe.line += span.width;
        }
        probe.started = true;
    }
}
