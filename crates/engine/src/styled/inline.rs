use super::*;
use crate::css::{Edges, OverflowWrap, TextStyle};
use std::num::NonZeroUsize;

#[derive(Clone, Copy)]
pub(super) struct InlineBox<'a> {
    pub style: &'a Computed,
    pub link: Option<usize>,
    // Borrow the DOM string header for one layout. A slice adds a length
    // word to every inline span, even on lines without IDs or controls.
    pub anchor: Option<&'a String>,
    pub basis: f64,
}

impl<'a> InlineBox<'a> {
    pub fn new(
        flow: &mut Flow<'_>,
        style: &'a Computed,
        link: Option<usize>,
        id: Option<&'a String>,
    ) -> Self {
        // Reserve IDs in tree order. Only their first owner can replace
        // the fallback coordinate after line breaking.
        let anchor = id.filter(|id| !flow.scene.anchors.contains_key(*id));
        if let Some(id) = anchor {
            flow.scene.anchors.insert(id.clone(), flow.block.next_y());
        }
        Self {
            style,
            link,
            anchor,
            basis: flow.block.width,
        }
    }

    pub fn needed(self) -> bool {
        let style = self.style;
        self.anchor.is_some()
            || style.background & 255 != 0
            || style.pictured()
            || style.stencil().is_some()
            || style.border_width != Edges::all(0.)
            || style.padding() != Edges::all(Length::Px(0.))
            || self.margin().left != 0.
            || self.margin().right != 0.
            || style.opacity() < 1.
            || !style.shadows().is_empty()
    }

    pub fn margin(self) -> Edges<f64> {
        self.resolve(self.style.margin(), Edges::all(0.))
    }

    pub fn inset(self) -> Edges<f64> {
        self.resolve(self.style.padding(), self.style.border_width)
    }

    /// Padding at the left and right.
    pub fn gutter(self) -> (f64, f64) {
        let padding = self.resolve(self.style.padding(), Edges::all(0.));
        (padding.left, padding.right)
    }

    fn resolve(self, values: Edges<Length>, extra: Edges<f64>) -> Edges<f64> {
        let length = |v| boxes::px(v, self.basis).unwrap_or_default();
        Edges {
            top: length(values.top) + extra.top,
            right: length(values.right) + extra.right,
            bottom: length(values.bottom) + extra.bottom,
            left: length(values.left) + extra.left,
        }
    }

    pub fn left(self) -> f64 {
        self.margin().left + self.inset().left
    }

    pub fn right(self) -> f64 {
        self.margin().right + self.inset().right
    }

    pub fn locate(self, scene: &mut Scene, y: f64) {
        if let Some(id) = self.anchor {
            scene.anchors.insert(id.to_owned(), y);
        }
    }
}

/// The parts of the inherited text style that a run depends on. Equal ones
/// let adjacent pieces of text join, whatever their indentation.
#[derive(Clone, Copy)]
pub(super) struct Voice<'a>(pub &'a TextStyle);

impl PartialEq for Voice<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
            || self.0.shift == other.0.shift && self.0.effect == other.0.effect
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Inline<'a> {
    pub font: Font,
    pub line_height: f64,
    pub color: u32,
    pub underline: bool,
    pub wrap: OverflowWrap,
    // A one-based index pays for the effect reference below, so spans
    // and suspended lines keep their storage budgets.
    link: Option<NonZeroUsize>,
    // Ordinary text carries no reference and keeps the direct callback.
    pub voice: Option<Voice<'a>>,
    pub inside: bool,
    pub hidden: bool,
}

impl<'a> Inline<'a> {
    pub fn new(style: &'a Computed, link: Option<usize>) -> Self {
        Self {
            font: style.font,
            line_height: style.line_height,
            color: style.color,
            underline: style.underline,
            wrap: if style.white_space().wraps() {
                style.overflow_wrap()
            } else {
                OverflowWrap::Normal
            },
            link: link.and_then(|i| NonZeroUsize::new(i + 1)),
            voice: style.run_style().map(Voice),
            inside: false,
            hidden: style.hidden(),
        }
    }

    pub fn link(&self) -> Option<usize> {
        self.link.map(|i| i.get() - 1)
    }
}

#[derive(Clone)]
pub(super) enum Part<'a> {
    Start(InlineBox<'a>),
    End,
    Indent,
    Text(String, Inline<'a>),
    Tabs(String, Inline<'a>),
    Marker(String, Inline<'a>),
    Image(Replacement<'a>),
    Ruby(Box<ruby::Column<'a>>),
    Atomic(atomic::Metrics),
    Origin {
        id: NodeId,
        link: Option<usize>,
        inline: bool,
    },
}

#[derive(Clone)]
pub(super) struct Span<'a> {
    pub part: Part<'a>,
    pub width: f64,
}

impl<'a> Span<'a> {
    pub fn pending(text: &str, style: Inline<'a>) -> Self {
        Self {
            part: Part::Text(text.to_owned(), style),
            width: 0.,
        }
    }

    pub fn measure(&mut self, measure: Measure<'_>) {
        match &self.part {
            Part::Text(text, style) => self.width = style.measure(text, measure),
            Part::Marker(text, style) => {
                self.width = marker::advance(text, style, measure);
            }
            _ => {}
        }
    }

    pub fn append(&mut self, text: &str, style: Inline<'a>) -> bool {
        if let Part::Text(buffer, current) = &mut self.part
            // The buffer already determines whether this piece starts a word.
            && *current == (Inline { inside: current.inside, ..style })
        {
            buffer.push_str(text);
            return true;
        }
        false
    }

    pub fn bare(&self) -> bool {
        matches!(self.part, Part::Image(image) if image.bare())
    }

    /// Edges and positions, which hold no content themselves.
    pub fn empty(&self) -> bool {
        matches!(
            self.part,
            Part::Start(_) | Part::End | Part::Indent | Part::Origin { .. }
        )
    }

    /// Height of the box and the distance of its center below the line's.
    pub fn extent(&self) -> (f64, f64) {
        let shift = match self.part {
            Part::Start(edge) => edge.style.shift(),
            Part::Text(_, style) | Part::Tabs(_, style) | Part::Marker(_, style) => style.shift(),
            _ => 0.,
        };
        (self.height(), shift)
    }

    fn height(&self) -> f64 {
        match self.part {
            Part::Start(edge) => edge.style.line_height,
            Part::End | Part::Indent | Part::Origin { .. } => 0.,
            // These grow the line from its baseline instead.
            Part::Image(_) | Part::Atomic(_) => 0.,
            Part::Text(_, style) | Part::Tabs(_, style) | Part::Marker(_, style) => {
                style.line_height
            }
            Part::Ruby(ref column) => column.height,
        }
    }
}
