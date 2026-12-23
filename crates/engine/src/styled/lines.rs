mod blocks;
pub(super) use blocks::Continuation;
mod content;
mod fit;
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
