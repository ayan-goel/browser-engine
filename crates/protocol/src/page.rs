//! Wire version 4. General pages use larger documents and vertical windows.
use crate::Error;
use crate::raster::pixel_bytes;

mod frame;
mod request;
mod scale;
mod scan;
#[cfg(not(target_family = "wasm"))]
mod script;
pub(crate) mod title;
pub use frame::{PageFrame, Pan};
pub use request::PageRequest;
pub use scale::Scale;
pub use scan::PageScan;
#[cfg(not(target_family = "wasm"))]
pub use script::{Body, MAX_PRESSES, Need, ScriptReply, ScriptRequest};

const VERSION: u8 = 4;
const HEADER: usize = 32;
/// Matches the extent already allowed for v1 geometry.
const MAX_EXTENT: u32 = 1 << 20;

/// Pixels of one frame. The offset counts whole rows of the page at the same
/// scale, which is one unless the request says otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Window {
    pub width: u16,
    pub height: u16,
    pub offset: u32,
}

impl Window {
    const BYTES: usize = 8;

    pub(crate) fn pixel_bytes(self) -> Result<usize, Error> {
        if self.offset > MAX_EXTENT {
            return Err(Error::Limit);
        }
        pixel_bytes(self.width, self.height)
    }

    fn encode(self) -> [u8; Self::BYTES] {
        let mut bytes = [0; Self::BYTES];
        bytes[..2].copy_from_slice(&self.width.to_le_bytes());
        bytes[2..4].copy_from_slice(&self.height.to_le_bytes());
        bytes[4..].copy_from_slice(&self.offset.to_le_bytes());
        bytes
    }

    fn decode(bytes: &[u8; Self::BYTES]) -> Self {
        let [a, b, c, d, offset @ ..] = *bytes;
        Self {
            width: u16::from_le_bytes([a, b]),
            height: u16::from_le_bytes([c, d]),
            offset: u32::from_le_bytes(offset),
        }
    }
}

/// Request and reply roles share one namespace, so neither direction can
/// be mistaken for the other.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Tag {
    Raster = 3,
    Frame = 6,
    Document = 7,
    Layout = 8,
    /// A raster request with an explicit scale.
    Scaled = 9,
    Panned = 10,
    PannedFrame = 11,
}
