use super::*;
use crate::css::{Edges, OverflowWrap};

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
            || style.gradient().is_some()
            || style.border_width != Edges::all(0.)
            || style.padding() != Edges::all(Length::Px(0.))
            || self.margin().left != 0.
            || self.margin().right != 0.
    }

    pub fn margin(self) -> Edges<f64> {
        self.resolve(self.style.margin(), Edges::all(0.))
    }

    pub fn inset(self) -> Edges<f64> {
        self.resolve(self.style.padding(), self.style.border_width)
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

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Inline {
    pub font: Font,
    pub line_height: f64,
    pub color: u32,
    pub underline: bool,
    pub wrap: OverflowWrap,
    pub link: Option<usize>,
}

impl Inline {
    pub fn new(style: &Computed, link: Option<usize>) -> Self {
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
            link,
        }
    }
}

#[derive(Clone)]
pub(super) enum Part<'a> {
    Start(InlineBox<'a>),
    End,
    Text(String, Inline),
    Tabs(String, Inline),
    Marker(String, Inline),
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

impl Span<'_> {
    pub fn pending(text: &str, style: Inline) -> Self {
        Self {
            part: Part::Text(text.to_owned(), style),
            width: 0.,
        }
    }

    pub fn measure(&mut self, measure: Measure<'_>) {
        if let Part::Text(text, style) | Part::Marker(text, style) = &self.part {
            self.width = measure(text, style.font);
        }
    }

    pub fn append(&mut self, text: &str, style: Inline) -> bool {
        if let Part::Text(buffer, current) = &mut self.part
            && *current == style
        {
            buffer.push_str(text);
            return true;
        }
        false
    }

    pub fn height(&self) -> f64 {
        match self.part {
            Part::Start(edge) => edge.style.line_height,
            Part::End | Part::Atomic(_) | Part::Origin { .. } => 0.,
            Part::Text(_, style) | Part::Tabs(_, style) | Part::Marker(_, style) => {
                style.line_height
            }
            Part::Image(image) if image.atomic() => 0.,
            Part::Image(image) => image.height(),
            Part::Ruby(ref column) => column.height,
        }
    }
}
