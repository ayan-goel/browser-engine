//! A track list together with the element that uses it.
use super::*;

/// A shared list with the font sizes of the element that declared it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tracks {
    list: Arc<List>,
    em: f64,
    rem: f64,
}

impl Tracks {
    pub(in crate::css::grid) fn new(list: Arc<List>, em: f64, rem: f64) -> Self {
        Self { list, em, rem }
    }

    pub fn runs(&self) -> &[(Range<usize>, Repeat)] {
        &self.list.runs
    }

    pub(in crate::css::grid) fn names(&self) -> &Lines {
        &self.list.names
    }

    pub fn len(&self) -> usize {
        self.list.tracks.len()
    }

    /// The minimum and maximum of one written track.
    pub fn track(&self, index: usize) -> [Breadth; 2] {
        let size = |v: &Size| {
            Breadth::Size(match v {
                Size::Auto => return Breadth::Auto,
                Size::MinContent => return Breadth::MinContent,
                Size::MaxContent => return Breadth::MaxContent,
                Size::Flex(n) => return Breadth::Flex(*n),
                Size::Length(m) => length(*m, self.em, self.rem),
                Size::Calc(sum) => sum.resolve(self.em, self.rem, true),
                Size::Bound(Bound(axis)) => axis.clone().resolve(self.em, self.rem),
            })
        };
        let [min, max] = &self.list.tracks[index];
        [size(min), size(max)]
    }
}

impl Breadth {
    /// The definite size, bounded so that sums of tracks stay finite.
    pub fn pixels(self, basis: Option<f64>) -> Option<f64> {
        match self {
            Self::Size(length) => Some(length.pixels(basis)?.clamp(0., MAX_SIZE)),
            _ => None,
        }
    }
}
