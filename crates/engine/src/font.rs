//! Latin shaping and outline rasterization, including supplied offline RTL runs.
mod ascii;
mod cmap;
mod compound;
mod curve;
mod outline;
mod positioned;
mod prefix;
mod raster;
mod scan;
mod sfnt;
mod shape;
mod shapes;
mod simple;
mod spacing;

#[cfg(test)]
mod metrics_tests;
#[cfg(test)]
mod outline_tests;
#[cfg(test)]
mod raster_tests;

use cmap::Cmap;
pub use outline::{Bounds, Outline, Point};
use outline::{Budget, Outlines};
pub use positioned::PositionedGlyph;
pub(crate) use prefix::Prefix;
pub use raster::Mask;
use sfnt::{Directory, signed, unsigned};
pub(crate) use shape::{MAX_SCALARS, is_mark};
pub(crate) use shapes::Shapes;
pub use spacing::Spacing;

const SERIF: &[u8] = include_bytes!("font/fixture/LiberationSerif-Regular.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontError {
    Malformed,
    Unsupported,
    InvalidSize,
    Cancelled,
    Limit,
}

type Result<T> = std::result::Result<T, FontError>;

pub struct Font<'a> {
    outlines: Outlines<'a>,
    cmap: Cmap<'a>,
    units: f64,
    count: u16,
    horizontal: &'a [u8],
    long_metrics: u16,
    pairs: &'a [u8],
    header: &'a [u8],
    ascii: std::sync::OnceLock<ascii::Ascii>,
}

#[derive(Debug)]
pub struct Metrics {
    pub ascent: f64,
    /// Positive distance below the baseline.
    pub descent: f64,
    pub line_gap: f64,
}

#[derive(Debug)]
pub struct Glyph {
    pub id: u16,
    /// Start of this cluster in the original UTF-8 string.
    pub cluster: usize,
    pub x: f64,
}

#[derive(Debug)]
pub struct Run {
    pub glyphs: Vec<Glyph>,
    pub advance: f64,
}

impl Font<'static> {
    pub fn bundled() -> Result<Self> {
        Self::parse(SERIF)
    }
}

impl<'a> Font<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        let tables = Directory::new(data)?;
        let head = tables.require(b"head")?;
        let units = unsigned(head, 18)?;
        let count = unsigned(tables.require(b"maxp")?, 4)?;
        let header = tables.require(b"hhea")?;
        let horizontal = tables.require(b"hmtx")?;
        let long_metrics = unsigned(header, 34)?;
        // Short metrics reuse the final advance. Require every bearing too so
        // that a truncated table cannot appear valid during measurement.
        if !(16..=16384).contains(&units)
            || !(1..=count).contains(&long_metrics)
            || horizontal.len() < 2 * (count as usize + long_metrics as usize)
        {
            return Err(FontError::Malformed);
        }
        let cmap = Cmap::new(tables.require(b"cmap")?)?;
        let pairs = sfnt::kern(tables.find(b"kern"))?;
        let outlines = Outlines::new(
            tables.require(b"glyf")?,
            tables.require(b"loca")?,
            signed(head, 50)?,
            count,
        )?;
        Ok(Self {
            outlines,
            cmap,
            units: units.into(),
            count,
            horizontal,
            long_metrics,
            pairs,
            header,
            ascii: Default::default(),
        })
    }

    // Every sandbox call starts fresh. Defer the printable kerning grid
    // so one plain paragraph does not pay for every weight of every family.
    // The face and its validated source tables are immutable.
    fn ascii(&self) -> &ascii::Ascii {
        self.ascii.get_or_init(|| ascii::Ascii::new(self))
    }

    /// Return unhinted contours in design units, with positive y pointing up.
    pub fn outline(&self, id: u16) -> Result<Outline> {
        self.outlines.read(id, &mut Budget::default())
    }

    fn scale(&self, px: f64) -> Result<f64> {
        // A bounded, finite scale keeps later pixel coordinates representable.
        if px > 0. && px <= 512. {
            Ok(px / self.units)
        } else {
            Err(FontError::InvalidSize)
        }
    }

    pub fn metrics(&self, px: f64) -> Result<Metrics> {
        let scale = self.scale(px)?;
        Ok(Metrics {
            ascent: f64::from(signed(self.header, 4)?) * scale,
            descent: -f64::from(signed(self.header, 6)?) * scale,
            line_gap: f64::from(signed(self.header, 8)?) * scale,
        })
    }
}
