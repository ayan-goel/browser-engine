mod blocks;
pub(super) use blocks::Continuation;
mod content;
mod intrinsic;
mod preserved;

use super::*;
use fragments::Fragment;
use inline::{Part, Span};

enum Next {
    Edge,
    Text,
    Image,
    PreservedSpace,
}

// A collapsed space may fall inside a box that opens or closes at
// the break. Keep its position relative to edges until the word fits.
struct Space {
    style: Inline,
    openings: usize,
    closings: usize,
    wraps: bool,
}

#[derive(Default)]
pub(super) struct Lines<'a> {
    // Intrinsic table probes reuse ordinary joining and forced breaks.
    // Maximum content disables soft wrapping without changing percentages.
    pub(super) max_content: bool,
    pub(super) widest: f64,
    pub(super) marker: Option<usize>,
    pub(super) block_font: Font,
    trailing: Option<WhiteSpace>,
    line: Vec<Span<'a>>,
    word: Vec<Span<'a>>,
    opening: Vec<InlineBox<'a>>,
    active: Vec<Fragment<'a>>,
    separator: Option<Space>,
    space: Option<Space>,
    suppress_space: bool,
    after_image: bool,
    boundary_wraps: Option<bool>,
    content_count: usize,
    width: f64,
}

impl<'a> Lines<'a> {
    pub fn start(&mut self, edge: InlineBox<'a>) {
        // An opening edge belongs to the next word, even across collapsed
        // whitespace or a soft break before an indivisible image.
        self.opening.push(edge);
    }

    pub fn end(&mut self, edge: InlineBox<'a>, flow: &mut Flow<'_>) {
        if !self.opening.is_empty() {
            if edge.left() == 0. && edge.right() == 0. {
                self.opening.pop();
                if let Some(space) = &mut self.space {
                    space.openings = space.openings.min(self.opening.len());
                }
                return;
            }
            // Closing an empty padded inline materializes its edges before
            // the next word. Keep its separator pending across further spaces.
            if edge.style.white_space() == WhiteSpace::PreserveBreaksNoWrap
                && let Some(space) = self.space.as_mut()
                && !space.wraps
            {
                // Until content or a forced break resolves this separator,
                // retain its insertion point across the materialized edges.
                space.closings += self.opening.len() - space.openings;
                space.openings = 0;
                self.open_edges();
            } else {
                if matches!(
                    edge.style.white_space(),
                    WhiteSpace::PreLine | WhiteSpace::PreserveBreaksNoWrap
                ) && self.space.as_ref().is_some_and(|space| space.wraps)
                {
                    self.suppress_space = true;
                }
                self.prepare(flow, Next::Edge);
            }
        }
        if let Some(space) = &mut self.space {
            space.closings += 1;
        }
        self.word.push(Span {
            part: Part::End,
            width: edge.right(),
        });
    }

    fn commit_word(&mut self, flow: &mut Flow<'_>) {
        if self.word.is_empty() {
            return;
        }
        // Measure each complete span once before testing the group. Measuring
        // every prefix of a long nowrap sequence would be quadratic.
        let hanging = self.trailing.take() == Some(WhiteSpace::PreWrap);
        if let Some(probe) = &mut flow.atomic.probe {
            self.measure_group(probe, flow.measure, hanging);
            return;
        }
        let mut standalone = 0.;
        for span in &mut self.word {
            span.measure(flow.measure);
            span.position_tabs(standalone, self.block_font, flow.measure);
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
            self.width = standalone;
            self.line.append(&mut self.word);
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
            next.position_tabs(candidate, self.block_font, flow.measure);
            candidate += next.width;
            if let Some(last) = tail.replace(next) {
                merged.push(last);
            }
        }
        merged.extend(tail);
        // Measurement can return infinity for over-budget runs. Preserve the
        // invalid run for replay refusal without merging the next word into it.
        let fit = if !self.max_content && hanging && candidate > flow.block.width {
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
            preserved::fit_width(candidate, &merged, flow.measure).max(minimum)
        } else {
            candidate
        };
        if !candidate.is_finite() || !self.max_content && fit > flow.block.width {
            self.flush(flow, None);
            self.width = standalone;
            self.line.append(&mut self.word);
        } else {
            self.line.truncate(first);
            self.line.extend(merged);
            self.width = candidate;
            self.word.clear();
        }
    }

    pub fn finish(&mut self, flow: &mut Flow<'_>, forced: Option<f64>) {
        if forced.is_some() {
            self.space = None;
            self.prepare(flow, Next::Edge);
            if self.suppress_space && self.separator.take().is_some() {
                // Only edges follow the separator. Discard its advance and
                // soft break together so padding alone cannot wrap.
                self.line.append(&mut self.word);
            }
        }
        self.commit_word(flow);
        self.space = None;
        self.separator = None;
        self.suppress_space = false;
        self.after_image = false;
        self.boundary_wraps = None;
        if let Some(probe) = &mut flow.atomic.probe {
            probe.finish();
        } else {
            self.flush(flow, forced);
        }
    }

    fn flush(&mut self, flow: &mut Flow<'_>, forced: Option<f64>) {
        if !self.line.is_empty() || forced.is_some() {
            self.widest = self.widest.max(flow.block.x + self.width);
            fragments::emit(
                flow,
                &mut self.line,
                &mut self.active,
                forced,
                self.marker.take(),
                self.block_font,
            );
            self.width = 0.;
        }
    }
}
