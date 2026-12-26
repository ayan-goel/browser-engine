use super::*;

impl<'a> Lines<'a> {
    pub fn position(&mut self, id: NodeId, link: Option<usize>, inline: bool, flow: &mut Flow<'_>) {
        // Follow the preceding word to its final line. A stand-alone point
        // must never open a line, consume a separator or create a break.
        if self.word.is_empty() && self.line.is_empty() {
            position::capture(&mut flow.scene, &flow.block, id, link);
            return;
        }
        let target = if self.word.is_empty() {
            &mut self.line
        } else {
            &mut self.word
        };
        target.push(Span {
            part: Part::Origin { id, link, inline },
            width: 0.,
        });
    }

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

    pub fn text(&mut self, text: &str, style: Inline<'a>, mode: WhiteSpace, flow: &mut Flow<'_>) {
        if !mode.collapses() {
            for (i, part) in text.split('\n').enumerate() {
                if i != 0 {
                    self.finish(flow, Some(style.line_height));
                }
                self.preserved(part, style, mode, flow);
            }
        } else {
            let marked = opportunity::possible(text);
            for part in text.split_inclusive(|c: char| c.is_ascii_whitespace()) {
                let word = part.trim_ascii_end();
                if marked {
                    self.parts(word, style, mode, flow);
                } else {
                    self.append(word, style, mode, flow);
                }
                if mode.preserves_breaks() && part.ends_with('\n') {
                    // The decoder already folded CRLF. Finish even an empty line
                    // and discard pending space from any preceding inline.
                    self.finish(flow, Some(style.line_height));
                    // Closing padding may occupy the next line before its first
                    // text or image. It cannot end trimming across inline edges.
                    self.suppress_space = true;
                } else if word.len() != part.len() && !self.suppress_space {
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

    pub fn word_part(&mut self, part: Span<'a>, wraps: bool, flow: &mut Flow<'_>) {
        self.prepare(flow, Next::Text);
        self.word.push(part);
        self.record_content(wraps);
    }

    /// Start an item's text with its marker. Nothing separates the two, and
    /// white space from the markup after it adds no second gap.
    pub fn lead(&mut self, edge: InlineBox<'a>, ordinal: i64, flow: &mut Flow<'_>) {
        if let Some(span) = marker::inside(edge, ordinal) {
            self.word_part(span, false, flow);
            self.suppress_space = true;
        }
    }

    pub fn image(
        &mut self,
        image: Replacement<'a>,
        marker: Option<Span<'a>>,
        parent_wraps: bool,
        flow: &mut Flow<'_>,
    ) {
        self.prepare(flow, Next::Image);
        // Keep a replaced item's label with its atomic box. An independent
        // image break here could strand the marker on the preceding line.
        if let Some(marker) = marker {
            self.word.push(marker);
        }
        self.word.push(Span {
            part: Part::Image(image),
            width: image.width(),
        });
        self.record_content(parent_wraps);
    }

    pub(super) fn append(
        &mut self,
        text: &str,
        style: Inline<'a>,
        mode: WhiteSpace,
        flow: &mut Flow<'_>,
    ) {
        if text.is_empty() {
            return;
        }
        self.prepare(flow, Next::Text);
        self.insert_text(self.word.len(), text, style);
        self.record_content(mode.wraps());
    }

    pub(super) fn record_content(&mut self, wraps: bool) {
        self.suppress_space = false;
        self.content_count += 1;
        self.boundary_wraps = Some(wraps);
    }

    pub(super) fn insert_text(&mut self, at: usize, text: &str, style: Inline<'a>) {
        if at == 0 || !self.word[at - 1].append(text, style) {
            self.word
                .insert(at, Span::pending(text, style.following(&self.word[..at])));
        }
    }

    pub(super) fn open_edges(&mut self) {
        self.word.extend(self.opening.drain(..).map(|edge| Span {
            part: Part::Start(edge),
            width: edge.left(),
        }));
    }

    pub(super) fn prepare(&mut self, flow: &mut Flow<'_>, next: Next) {
        let image = matches!(next, Next::Image);
        // Delay commitment until the next content so closing edges after
        // trailing spaces still count toward the preceding word's width.
        let preserved_break = match self.trailing {
            Some(WhiteSpace::BreakSpaces) => !matches!(next, Next::Edge),
            Some(WhiteSpace::PreWrap) => matches!(next, Next::Text | Next::Image),
            _ => false,
        };
        if preserved_break
            || self.space.as_ref().is_some_and(|space| space.wraps)
            || (image || self.after_image) && self.boundary_wraps == Some(true)
        {
            self.commit_word(flow);
            self.separator = self.space.take();
        }
        self.after_image = image;
        let end = self.word.len();
        self.open_edges();
        if let Some(space) = self.space.take()
            && self.boundary_wraps.is_some()
        {
            // This space cannot break. Keep it inside the unbreakable group,
            // on the original side of any pending inline padding or link.
            let at = end - space.closings + space.openings;
            self.insert_text(at, " ", space.style);
        }
    }

    pub fn into_row(mut self, measure: Measure<'_>) -> Vec<Span<'a>> {
        // INVARIANT: a ruby row contains only no-wrap text and inline edges.
        // Trailing collapsible whitespace never becomes part of its width.
        debug_assert!(self.line.is_empty() && self.opening.is_empty());
        for span in &mut self.word {
            span.measure(measure);
        }
        self.word
    }
}
