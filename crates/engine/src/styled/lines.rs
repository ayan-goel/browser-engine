mod blocks;

use super::*;
use fragments::Fragment;
use inline::{Part, Span};

// A collapsed space may fall inside a box that opens or closes at
// the break. Keep its position relative to edges until the word fits.
struct Space {
    style: Inline,
    openings: usize,
    closings: usize,
}

#[derive(Default)]
pub(super) struct Lines<'a> {
    line: Vec<Span<'a>>,
    word: Vec<Span<'a>>,
    opening: Vec<InlineBox<'a>>,
    active: Vec<Fragment<'a>>,
    separator: Option<Space>,
    space: Option<Space>,
    after_image: bool,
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
            self.prepare(flow, false);
        }
        if let Some(space) = &mut self.space {
            space.closings += 1;
        }
        self.word.push(Span {
            part: Part::End,
            width: edge.right(),
        });
    }

    pub fn text(&mut self, text: &str, style: Inline, pre: bool, flow: &mut Flow<'_>) {
        if pre {
            for (i, part) in text.split('\n').enumerate() {
                if i != 0 {
                    self.finish(flow, Some(style.line_height));
                }
                self.append(part, style, flow);
            }
        } else {
            for part in text.split_inclusive(|c: char| c.is_ascii_whitespace()) {
                let word = part.trim_ascii_end();
                self.append(word, style, flow);
                if word.len() != part.len() {
                    self.space.get_or_insert(Space {
                        style,
                        openings: self.opening.len(),
                        closings: 0,
                    });
                }
            }
        }
    }

    pub fn image(&mut self, image: Replacement<'a>, flow: &mut Flow<'_>) {
        self.prepare(flow, true);
        self.word.push(Span {
            part: Part::Image(image),
            width: image.width(),
        });
    }

    fn append(&mut self, text: &str, style: Inline, flow: &mut Flow<'_>) {
        if text.is_empty() {
            return;
        }
        self.prepare(flow, false);
        if !self
            .word
            .last_mut()
            .is_some_and(|s| s.append(text, style, flow.measure))
        {
            self.word.push(Span::text(text, style, flow.measure));
        }
    }

    fn prepare(&mut self, flow: &mut Flow<'_>, image: bool) {
        // Delay commitment until the next content so closing edges after
        // trailing spaces still count toward the preceding word's width.
        if self.space.is_some() || image || self.after_image {
            self.commit_word(flow);
            self.separator = self.space.take();
        }
        self.after_image = image;
        self.word.extend(self.opening.drain(..).map(|edge| Span {
            part: Part::Start(edge),
            width: edge.left(),
        }));
    }

    fn commit_word(&mut self, flow: &mut Flow<'_>) {
        if self.word.is_empty() {
            return;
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
            self.width = self.word.iter().map(|s| s.width).sum();
            self.line.append(&mut self.word);
            return;
        }
        // A joined advance can differ from its parts. Preserve the original
        // tail until the whole word, including its last edge, fits.
        let split = self.line.len() - space.as_ref().map_or(0, |s| s.closings);
        let first = split.saturating_sub(1);
        let openings = space.as_ref().map_or(0, |s| s.openings);
        let added = space.map(|s| Span::text(" ", s.style, flow.measure));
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
                if last.append(text, *style, flow.measure) {
                    candidate += last.width - previous;
                    continue;
                }
            }
            candidate += span.width;
            if let Some(last) = tail.replace(span.clone()) {
                merged.push(last);
            }
        }
        merged.extend(tail);
        if candidate > flow.block.width {
            self.flush(flow, None);
            self.width = self.word.iter().map(|s| s.width).sum();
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
            self.prepare(flow, false);
        }
        self.commit_word(flow);
        self.space = None;
        self.separator = None;
        self.after_image = false;
        self.flush(flow, forced);
    }

    fn flush(&mut self, flow: &mut Flow<'_>, forced: Option<f64>) {
        if !self.line.is_empty() || forced.is_some() {
            fragments::emit(flow, &mut self.line, &mut self.active, forced);
            self.width = 0.;
        }
    }
}
