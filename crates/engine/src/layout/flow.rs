use super::{Font, Run, Scene, Style};

struct BreakPoint {
    run: usize,
    prefix_len: usize,
}

pub(super) struct Flow<'a> {
    pub scene: Scene,
    pub left: f64,
    pub y: f64,
    right: f64,
    measure: &'a dyn Fn(&str, Font) -> f64,
    line_start: usize,
    pending_space: Option<Style>,
    last_break: Option<BreakPoint>,
    gap: f64,
}

impl<'a> Flow<'a> {
    pub fn new(width: f64, measure: &'a dyn Fn(&str, Font) -> f64) -> Self {
        // Center the text column to keep long paragraphs readable on wide windows.
        let left = ((width - 680.) / 2.).max((width * 0.08).min(36.));
        Self {
            scene: Scene::default(),
            left,
            y: 44.,
            right: width - left,
            measure,
            line_start: 0,
            pending_space: None,
            last_break: None,
            gap: 0.,
        }
    }

    fn cursor(&self) -> f64 {
        self.scene.runs[self.line_start..]
            .last()
            .map_or(self.left, |r| r.x + r.width)
    }

    fn append(&mut self, text: &str, style: Style) {
        let separator = self
            .pending_space
            .take()
            .filter(|_| self.line_start < self.scene.runs.len());
        let runs = &mut self.scene.runs;
        let merge = runs[self.line_start..]
            .last()
            .is_some_and(|r| r.font == style.font && r.link == style.link);
        if merge {
            let index = runs.len() - 1;
            let prev = &mut runs[index];
            if separator.is_some() {
                self.last_break = Some(BreakPoint {
                    run: index,
                    prefix_len: prev.text.len(),
                });
                prev.text.push(' ');
            }
            // Measure the complete run. Summing rounded word advances would
            // make the painted text drift from its hit target.
            prev.text.push_str(text);
            prev.width = (self.measure)(&prev.text, style.font);
        } else {
            let mut x = self.cursor();
            if let Some(space) = separator {
                self.last_break = Some(BreakPoint {
                    run: self.scene.runs.len(),
                    prefix_len: 0,
                });
                x += (self.measure)(" ", space.font);
            }
            self.scene.runs.push(Run {
                text: text.into(),
                x,
                y: self.y,
                width: (self.measure)(text, style.font),
                height: (style.font.size * 1.25).ceil(),
                font: style.font,
                link: style.link,
                effect: None,
            });
        }

        if self.cursor() > self.right {
            if let Some(at) = self.last_break.take() {
                self.wrap_word(at);
            }
        }
    }

    fn wrap_word(&mut self, at: BreakPoint) {
        // Punctuation or a style change can complete a word after the first
        // fragment fit. Move the whole word back to the last legal break.
        let mut tail = self.scene.runs.split_off(at.run);
        if at.prefix_len > 0 {
            let first = &mut tail[0];
            let suffix = first.text.split_off(at.prefix_len + 1);
            let mut prefix = std::mem::replace(&mut first.text, suffix);
            prefix.truncate(at.prefix_len);
            self.scene.runs.push(Run {
                width: (self.measure)(&prefix, first.font),
                text: prefix,
                effect: None,
                ..*first
            });
            first.width = (self.measure)(&first.text, first.font);
        }
        self.break_line(Font::default());
        for mut run in tail {
            run.x = self.cursor();
            run.y = self.y;
            self.scene.runs.push(run);
        }
    }

    pub fn text(&mut self, text: &str, style: Style) {
        if style.pre {
            for (index, line) in text.split('\n').enumerate() {
                if index > 0 {
                    self.break_line(style.font);
                }
                if !line.is_empty() {
                    self.append(line, style);
                }
            }
            return;
        }
        // A trailing space might precede a line break or continue in a sibling.
        // Delay it until the following word decides which line owns the space.
        for piece in text.split_inclusive(|c: char| c.is_ascii_whitespace()) {
            let word = piece.trim_ascii_end();
            if !word.is_empty() {
                self.append(word, style);
            }
            if word.len() < piece.len() {
                self.pending_space = Some(style);
            }
        }
    }

    pub fn break_line(&mut self, font: Font) {
        let line_height = self.scene.runs[self.line_start..]
            .iter()
            .map(|r| r.font.size)
            .fold(font.size, f64::max);
        self.y += (line_height * 1.55).ceil();
        self.line_start = self.scene.runs.len();
        self.pending_space = None;
        self.last_break = None;
        self.gap = 0.;
    }

    pub fn block(&mut self, margin: f64) {
        if self.line_start < self.scene.runs.len() {
            self.break_line(Font::default());
        }
        // Adjacent paragraph and heading margins share a single gap.
        if !self.scene.runs.is_empty() && margin > self.gap {
            self.y += margin - self.gap;
            self.gap = margin;
        }
        self.pending_space = None;
    }

    pub fn finish(mut self) -> Scene {
        self.block(0.);
        self.scene.emit_reader_text();
        self.scene.height = self.y + 48.;
        self.scene
    }
}

impl Flow<'_> {
    pub(super) fn marker(&mut self, text: String, font: Font) {
        // Hang list markers outside the text column so wrapped lines stay aligned.
        let width = (self.measure)(&text, font);
        self.scene.runs.push(Run {
            text,
            x: self.left - width - 10.,
            y: self.y,
            width,
            height: (font.size * 1.25).ceil(),
            font,
            link: None,
            effect: None,
        });
        self.line_start = self.scene.runs.len();
    }
}
