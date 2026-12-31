mod blocks;
pub(super) use blocks::Continuation;
mod content;
mod cut;
mod emergency;
mod fit;
mod indent;
mod intrinsic;
mod opportunity;
mod preserved;

use super::*;
use fragments::{Alignment, Fragment};
use inline::{Part, Span};

enum Next {
    Edge,
    Text,
    Image,
    PreservedSpace,
}

// A collapsed space may fall inside a box that opens or closes at
// the break. Keep its position relative to edges until the word fits.
struct Space<'a> {
    style: Inline<'a>,
    openings: usize,
    closings: usize,
    wraps: bool,
}

#[derive(Default)]
pub(super) struct Lines<'a> {
    // Intrinsic table probes reuse ordinary joining and forced breaks.
    // Maximum content disables soft wrapping without changing percentages.
    pub(super) table_probe: Option<table::Probe>,
    pub(super) widest: f64,
    pub(super) marker: Option<marker::Outside>,
    pub(super) block_style: Option<&'a Computed>,
    // A pending word can wrap before it becomes part of the current line.
    // Track each suffix separately, even when shaping merges adjacent modes.
    pending_hang: usize,
    line_hang: usize,
    trailing: Option<WhiteSpace>,
    line: Vec<Span<'a>>,
    word: Vec<Span<'a>>,
    opening: Vec<InlineBox<'a>>,
    active: Vec<Fragment<'a>>,
    separator: Option<Space<'a>>,
    space: Option<Space<'a>>,
    suppress_space: bool,
    // The next line is its container's first and may take an indentation.
    indents: bool,
    after_image: bool,
    /// Lines of the current block so far, for a limit on them.
    count: u16,
    boundary_wraps: Option<bool>,
    content_count: usize,
    width: f64,
}

impl<'a> Lines<'a> {
    pub(super) fn for_block(style: &'a Computed) -> Self {
        Self {
            block_style: Some(style),
            ..Self::default()
        }
    }

    pub(super) fn font(&self) -> Font {
        self.block_style.map_or_else(Font::default, |s| s.font)
    }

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

    pub fn finish(&mut self, flow: &mut Flow<'_>, forced: Option<f64>) {
        if forced.is_some() {
            self.space = None;
            self.prepare(flow, Next::Edge);
            if self.suppress_space && self.separator.take().is_some() {
                // Only edges follow the separator. Discard its advance and
                // soft break together so padding alone cannot wrap.
                self.width += self.word.iter().map(|edge| edge.width).sum::<f64>();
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
            self.flush(flow, forced, 0);
        }
    }

    fn flush(&mut self, flow: &mut Flow<'_>, forced: Option<f64>, hanging: usize) {
        if !self.line.is_empty() || forced.is_some() {
            self.widest = self.widest.max(flow.block.x + self.width);
            let font = self.font();
            let align = self
                .block_style
                .map_or_else(Default::default, Computed::text_align);
            // Only soft breaks hang the full pre-wrap suffix. Keep all
            // advances in the original spans for decoration and link hits.
            let width = if hanging > 0
                && self.width.is_finite()
                && !matches!(
                    align,
                    crate::css::TextAlign::Start | crate::css::TextAlign::Left
                ) {
                preserved::fit_width(self.width, &self.line, flow.measure, hanging)
            } else {
                self.width
            };
            let cut = self.block_style.map_or((false, None), Computed::cut);
            let mark = cut::Mark::new(flow);
            let first = mark.first();
            fragments::emit(
                flow,
                &mut self.line,
                &mut self.active,
                forced,
                self.marker.take(),
                font,
                Alignment { align, width },
            );
            self.count = self.count.saturating_add(1);
            if let Some(limit) = cut.1
                && self.count > limit
            {
                // Lay the line out before taking it back, because inline
                // boxes that open or close on it still have to.
                mark.undo(flow);
                if self.count == limit + 1 {
                    let row = |item: &Item| item.bounds.y;
                    let last = flow.scene.items.iter().rev();
                    let mut texts = last.filter(|i| matches!(i.paint, Paint::Text { .. }));
                    if let Some(bottom) = texts.next().map(row) {
                        let same = |item: &Item| (row(item) - bottom).abs() < 1.;
                        let items = &flow.scene.items;
                        let back = items.iter().rev().take_while(|item| same(item)).count();
                        let (from, right) = (items.len() - back, flow.block.x + flow.block.width);
                        cut::shorten(flow, from, right, true);
                    }
                }
            } else if cut.0 && self.width > flow.block.width {
                cut::shorten(flow, first, flow.block.x + flow.block.width, false);
            }
            self.width = 0.;
            self.line_hang = 0;
            self.indents = false;
        }
    }
}
