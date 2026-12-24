//! One track with its two sizing functions and the sizes they produce.
use crate::css::Breadth;

/// A track sizing function whose percentages already have their basis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Side {
    Fixed(f64),
    Auto,
    Min,
    Max,
    Flex(f64),
}

impl Side {
    fn new(breadth: Breadth, basis: Option<f64>) -> Self {
        match breadth {
            Breadth::Auto => Self::Auto,
            Breadth::MinContent => Self::Min,
            Breadth::MaxContent => Self::Max,
            Breadth::Flex(factor) => Self::Flex(factor),
            // A percentage of an unknown size behaves as auto.
            Breadth::Size(_) => breadth.pixels(basis).map_or(Self::Auto, Self::Fixed),
        }
    }

    pub fn intrinsic(self) -> bool {
        matches!(self, Self::Auto | Self::Min | Self::Max)
    }

    // An automatic maximum grows to the content's preferred size.
    pub fn preferred(self) -> bool {
        matches!(self, Self::Auto | Self::Max)
    }

    pub fn flex(self) -> Option<f64> {
        match self {
            Self::Flex(factor) => Some(factor),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Track {
    source: [Breadth; 2],
    pub min: Side,
    pub max: Side,
    pub base: f64,
    pub limit: f64,
    // Set while the last two growth steps run.
    pub growable: bool,
    /// An empty auto-fit track, which also loses its gap.
    pub collapsed: bool,
}

impl Track {
    pub fn new(source: [Breadth; 2], basis: Option<f64>) -> Self {
        let mut track = Self {
            source,
            min: Side::Auto,
            max: Side::Auto,
            base: 0.,
            limit: 0.,
            growable: false,
            collapsed: false,
        };
        track.resolve(basis);
        track
    }

    pub fn resolve(&mut self, basis: Option<f64>) {
        if !self.collapsed {
            [self.min, self.max] = self.source.map(|side| Side::new(side, basis));
        }
    }

    pub fn collapse(&mut self) {
        (self.min, self.max) = (Side::Fixed(0.), Side::Fixed(0.));
        self.collapsed = true;
    }

    /// Whether contents can never affect this track in a container whose
    /// size is `definite`.
    pub fn independent(&self, definite: bool) -> bool {
        matches!(self.min, Side::Fixed(_))
            && match self.max {
                Side::Fixed(_) => true,
                Side::Flex(_) => definite,
                _ => false,
            }
    }

    /// Whether a percentage still waits for the container's own size.
    pub fn cyclic(&self) -> bool {
        let unknown = |b: &Breadth| matches!(b, Breadth::Size(_)) && b.pixels(None).is_none();
        !self.collapsed && self.source.iter().any(unknown)
    }

    // The size that a growth limit starts from while it is infinite.
    pub fn ceiling(&self) -> f64 {
        if self.limit.is_finite() {
            self.limit
        } else {
            self.base
        }
    }
}
