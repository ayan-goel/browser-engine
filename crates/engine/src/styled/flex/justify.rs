//! Main axis offsets for a line whose used sizes are already final.
use crate::css::Content;

#[derive(Debug, Default, PartialEq)]
pub(super) struct Spacing {
    pub start: f64,
    pub between: f64,
}

impl Spacing {
    // Distribution never overlaps items. With no spare space it falls back
    // to the start edge, while end and center overflow on purpose.
    pub fn new(content: Content, free: f64, count: usize) -> Self {
        let n = count as f64;
        let (start, between) = match content {
            Content::End | Content::Right | Content::FlexEnd => (free, 0.),
            Content::Center => (free / 2., 0.),
            Content::Between if free > 0. && count > 1 => (0., free / (n - 1.)),
            Content::Around if free > 0. => (free / n / 2., free / n),
            Content::Evenly if free > 0. => (free / (n + 1.), free / (n + 1.)),
            _ => (0., 0.),
        };
        Self { start, between }
    }
}
