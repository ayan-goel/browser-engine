use super::*;
use boxes::fill;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Inline {
    image: Option<usize>,
    pub font: Font,
    pub line_height: f64,
    pub color: u32,
    pub background: u32,
    pub underline: bool,
    pub link: Option<usize>,
}

impl Inline {
    pub fn new(style: &Computed, link: Option<usize>) -> Self {
        Self {
            image: None,
            font: style.font,
            line_height: style.line_height,
            color: style.color,
            background: if style.display == Display::Inline {
                style.background
            } else {
                0
            },
            underline: style.underline,
            link,
        }
    }
}

#[derive(Clone)]
struct Span {
    text: String,
    style: Inline,
    width: f64,
}

#[derive(Default)]
pub(super) struct Lines {
    line: Vec<Span>,
    word: Vec<Span>,
    space: Option<Inline>,
    width: f64,
}

impl Lines {
    pub fn text(&mut self, text: &str, style: Inline, pre: bool, flow: &mut Flow<'_>) {
        if pre {
            for (i, part) in text.split('\n').enumerate() {
                if i != 0 {
                    self.finish(flow, Some(style.line_height));
                }
                self.append(part, style, flow.measure);
            }
        } else {
            for part in text.split_inclusive(|c: char| c.is_ascii_whitespace()) {
                let word = part.trim_ascii_end();
                self.append(word, style, flow.measure);
                if word.len() != part.len() {
                    self.commit_word(flow);
                    self.space.get_or_insert(style);
                }
            }
        }
    }

    pub fn image(
        &mut self,
        index: usize,
        (width, height): (f64, f64),
        mut style: Inline,
        flow: &mut Flow<'_>,
    ) {
        self.commit_word(flow);
        if width <= 0. || height <= 0. {
            return;
        }
        style.image = Some(index);
        style.line_height = height;
        self.word.push(Span {
            text: String::new(),
            style,
            width,
        });
        self.commit_word(flow);
    }

    fn append(&mut self, text: &str, style: Inline, measure: Measure<'_>) {
        if text.is_empty() {
            return;
        }
        if let Some(last) = self.word.last_mut().filter(|s| s.style == style) {
            last.text.push_str(text);
            last.width = measure(&last.text, style.font);
        } else {
            self.word.push(Span {
                text: text.into(),
                style,
                width: measure(text, style.font),
            });
        }
    }

    fn commit_word(&mut self, flow: &mut Flow<'_>) {
        if self.word.is_empty() {
            return;
        }
        // The final fragment can force the entire multi-style word to move.
        // Measure across the space before deciding, as kerning and rounding
        // can make the joined advance differ from the sum of its parts.
        let space = self.space.take().filter(|_| !self.line.is_empty());
        let breakable = space.is_some()
            || self.word[0].style.image.is_some()
            || self.line.last().is_some_and(|s| s.style.image.is_some());
        let mut candidate = self.width;
        let original = self.line.pop();
        let mut tail = original.clone();
        let added = space.map(|style| Span {
            text: " ".into(),
            style,
            width: (flow.measure)(" ", style.font),
        });
        let mut merged = Vec::new();
        for span in added.iter().chain(&self.word) {
            if let Some(last) = tail
                .as_mut()
                .filter(|s| s.style.image.is_none() && s.style == span.style)
            {
                candidate -= last.width;
                last.text.push_str(&span.text);
                last.width = (flow.measure)(&last.text, span.style.font);
                candidate += last.width;
            } else {
                candidate += span.width;
                if let Some(last) = tail.replace(span.clone()) {
                    merged.push(last);
                }
            }
        }
        merged.extend(tail);
        if breakable && original.is_some() && candidate > flow.block.width {
            if let Some(last) = original {
                self.line.push(last);
            }
            self.flush(flow, None);
            self.width = self.word.iter().map(|s| s.width).sum();
            self.line.append(&mut self.word);
        } else {
            self.line.extend(merged);
            self.width = candidate;
            self.word.clear();
        }
    }

    pub fn finish(&mut self, flow: &mut Flow<'_>, forced: Option<f64>) {
        self.commit_word(flow);
        self.space = None;
        self.flush(flow, forced);
    }

    fn flush(&mut self, flow: &mut Flow<'_>, forced: Option<f64>) {
        if self.line.is_empty() && forced.is_none() {
            return;
        }
        let block = &mut flow.block;
        block.gap();
        let height = self
            .line
            .iter()
            .map(|p| p.style.line_height)
            .fold(forced.unwrap_or(0.).max(block.line_height), f64::max);
        let mut x = block.x;
        for span in self.line.drain(..) {
            let style = span.style;
            let width = span.width;
            if let Some(index) = style.image {
                let bounds = Rect {
                    x,
                    y: block.y + height - style.line_height,
                    width,
                    height: style.line_height,
                };
                flow.scene.items.push(Item {
                    bounds,
                    clip: None,
                    link: style.link,
                    paint: Paint::Image { index },
                });
                x += width;
                continue;
            }
            let run = Run {
                text: span.text,
                x,
                y: block.y + (height - style.line_height) / 2.,
                width,
                height: style.line_height,
                font: style.font,
                link: style.link,
            };
            let bounds = run.bounds();
            let scene = &mut flow.scene;
            fill(scene, bounds, style.background, style.link);
            scene.items.push(Item {
                bounds,
                clip: None,
                link: style.link,
                paint: Paint::Text {
                    run: scene.runs.len(),
                    color: Some(style.color),
                    underline: style.underline,
                },
            });
            scene.runs.push(run);
            x += width;
        }
        block.y += height;
        self.width = 0.;
    }
}
