use super::*;

impl<'a> Lines<'a> {
    pub fn content_count(&self) -> usize {
        self.content_count
    }

    pub fn restore_wrap(&mut self, before: usize, wraps: bool) {
        // The last item's ancestors govern an adjacent image boundary.
        // An empty subtree must not replace the last item's context.
        if self.content_count != before && self.boundary_wraps.is_some() {
            self.boundary_wraps = Some(wraps);
        }
    }

    pub fn text(&mut self, text: &str, style: Inline, mode: WhiteSpace, flow: &mut Flow<'_>) {
        if !mode.collapses() {
            for (i, part) in text.split('\n').enumerate() {
                if i != 0 {
                    self.finish(flow, Some(style.line_height));
                }
                self.append(part, style, mode, flow);
            }
        } else {
            for part in text.split_inclusive(|c: char| c.is_ascii_whitespace()) {
                let word = part.trim_ascii_end();
                self.append(word, style, mode, flow);
                if word.len() != part.len() {
                    // Later collapsed spaces retain their break opportunities,
                    // even though the first space owns the visible advance.
                    let space = self.space.get_or_insert(Space {
                        style,
                        openings: self.opening.len(),
                        closings: 0,
                        wraps: false,
                    });
                    space.wraps |= mode.wraps();
                }
            }
        }
    }

    pub fn image(&mut self, image: Replacement<'a>, parent_wraps: bool, flow: &mut Flow<'_>) {
        self.prepare(flow, true);
        self.word.push(Span {
            part: Part::Image(image),
            width: image.width(),
        });
        self.content_count += 1;
        self.boundary_wraps = Some(parent_wraps);
    }

    fn append(&mut self, text: &str, style: Inline, mode: WhiteSpace, flow: &mut Flow<'_>) {
        if text.is_empty() {
            return;
        }
        self.prepare(flow, false);
        self.insert_text(self.word.len(), text, style);
        self.content_count += 1;
        self.boundary_wraps = Some(mode.wraps());
    }

    fn insert_text(&mut self, at: usize, text: &str, style: Inline) {
        if at == 0 || !self.word[at - 1].append(text, style) {
            self.word.insert(at, Span::pending(text, style));
        }
    }

    pub(super) fn prepare(&mut self, flow: &mut Flow<'_>, image: bool) {
        // Delay commitment until the next content so closing edges after
        // trailing spaces still count toward the preceding word's width.
        if self.space.as_ref().is_some_and(|space| space.wraps)
            || (image || self.after_image) && self.boundary_wraps == Some(true)
        {
            self.commit_word(flow);
            self.separator = self.space.take();
        }
        self.after_image = image;
        let end = self.word.len();
        self.word.extend(self.opening.drain(..).map(|edge| Span {
            part: Part::Start(edge),
            width: edge.left(),
        }));
        if let Some(space) = self.space.take()
            && self.boundary_wraps.is_some()
        {
            // This space cannot break. Keep it inside the unbreakable group,
            // on the original side of any pending inline padding or link.
            let at = end - space.closings + space.openings;
            self.insert_text(at, " ", space.style);
        }
    }
}
