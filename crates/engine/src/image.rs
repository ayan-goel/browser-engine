//! Document-owned raster images for the bundled reader.
#![forbid(unsafe_code)]

mod gif;
#[cfg(not(target_arch = "wasm32"))]
pub use gif::sequence::{GifSelection, gif_frame};
mod header;
pub use header::measure;
mod inline;
pub use inline::inline;
mod jpeg;
mod png;
#[cfg(test)]
mod tests;
mod visible;
mod webp;

use crate::{css::Backdrop, svg::Drawing};
use std::sync::Arc;

const MAX_ENCODED: usize = 8 << 20;
const MAX_LIVE: usize = 128 << 20;
const MAX_PIXELS: usize = 16_000_000;
const MAX_AXIS: u32 = 16_384;
const MAX_IMAGES: usize = 100_000;

/// The RGBA8 store can hold this many pixels across completed images.
pub const MAX_DOCUMENT_PIXELS: usize = MAX_LIVE / 4;

/// Expansion counts from validated headers. Compressed length alone cannot
/// distinguish a sparse GIF screen from a full one or include JPEG padding.
#[derive(Debug, PartialEq, Eq)]
pub enum Expansion {
    PngFilteredBytes(usize),
    GifIndices(usize),
    JpegBlocks(usize),
    WebpPixels(usize),
}

#[derive(Clone)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// Top-down, tightly packed RGBA8 with straight alpha.
    pub rgba: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    Unsupported,
    Malformed,
    Limit(&'static str),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported => f.write_str("Unsupported image format."),
            Self::Malformed => f.write_str("Invalid image data."),
            Self::Limit(resource) => write!(f, "Image resource limit exceeded ({resource})."),
        }
    }
}

impl std::error::Error for DecodeError {}

#[derive(Clone)]
enum Entry {
    /// Only the size so far.
    Expected(u32, u32),
    Bitmap(Image),
    Drawing(Arc<Drawing>),
}

/// Indices are valid only in the owning document. Drop the store on replacement.
#[derive(Clone, Default)]
pub struct Images {
    entries: Vec<Entry>,
    /// Layers behind boxes, in the order they paint.
    layers: Vec<Backdrop>,
    live_bytes: usize,
}

impl Images {
    /// Decoded bytes held now, so a caller can refuse a copy it cannot afford.
    pub fn live_bytes(&self) -> usize {
        self.live_bytes
    }

    pub fn decode(&mut self, bytes: &[u8]) -> Result<usize, DecodeError> {
        self.decode_if(bytes, |_, _| true)
    }

    /// Offer output pixels and codec work once before expansion and RGBA
    /// allocation. Refusal leaves the store untouched. An admitted stream
    /// can still fail validation, so callers must account for attempted work.
    pub fn decode_if(
        &mut self,
        bytes: &[u8],
        admit: impl FnOnce(usize, Expansion) -> bool,
    ) -> Result<usize, DecodeError> {
        let index = self.entries.len();
        if index >= MAX_IMAGES {
            return Err(DecodeError::Limit("image count"));
        }
        let image = self.read(bytes, admit)?;
        self.publish(index, image)
    }

    /// Hold a place for a picture whose size is known.
    pub fn expect(&mut self, (width, height): (u32, u32)) -> Option<usize> {
        let index = self.entries.len();
        (index < MAX_IMAGES).then(|| {
            self.entries.push(Entry::Expected(width, height));
            index
        })
    }

    /// Decode a picture into the place held for it. Refusals and damage
    /// leave the place empty, and an empty place paints nothing.
    pub fn fulfill(
        &mut self,
        index: usize,
        bytes: &[u8],
        admit: impl FnOnce(usize, Expansion) -> bool,
    ) -> Result<(), DecodeError> {
        if !matches!(self.entries.get(index), Some(Entry::Expected(..))) {
            return Err(DecodeError::Unsupported);
        }
        let image = self.read(bytes, admit)?;
        self.live_bytes += image.rgba.len();
        self.entries[index] = Entry::Bitmap(image);
        Ok(())
    }

    fn read(
        &self,
        bytes: &[u8],
        admit: impl FnOnce(usize, Expansion) -> bool,
    ) -> Result<Image, DecodeError> {
        // Bound input work before parsing. Tiny images also need a slot limit
        // because their metadata can outweigh the pixels.
        if bytes.len() > MAX_ENCODED {
            return Err(DecodeError::Limit("encoded bytes"));
        }
        let remaining = MAX_LIVE - self.live_bytes;
        let check = |rgba_bytes: usize, expansion| {
            admit(rgba_bytes / 4, expansion)
                .then_some(())
                .ok_or(DecodeError::Limit("decode work"))
        };
        if bytes.starts_with(png::SIGNATURE) {
            png::decode_with(bytes, remaining, check)
        } else if bytes.starts_with(jpeg::SIGNATURE) {
            jpeg::decode_with(bytes, remaining, check)
        } else if gif::SIGNATURES.iter().any(|s| bytes.starts_with(s)) {
            gif::decode_with(bytes, remaining, check)
        } else if webp::is(bytes) {
            webp::decode_with(bytes, remaining, check)
        } else {
            Err(DecodeError::Unsupported)
        }
    }

    /// Import one complete straight-alpha RGBA8 frame after decoding in a
    /// separate fixture process. This entry point never accepts encoded data.
    pub fn insert_rgba(
        &mut self,
        width: u32,
        height: u32,
        bytes: &[u8],
    ) -> Result<usize, DecodeError> {
        let index = self.entries.len();
        if index >= MAX_IMAGES {
            return Err(DecodeError::Limit("image count"));
        }
        // Verify dimensions and the exact stride before copying. A borrowed
        // buffer can have unaccounted capacity or belong to a retired reply.
        let size = rgba_len(width, height, MAX_LIVE - self.live_bytes)?;
        if bytes.len() != size {
            return Err(DecodeError::Malformed);
        }
        let mut rgba = Vec::new();
        rgba.try_reserve_exact(size)
            .map_err(|_| DecodeError::Limit("allocation"))?;
        rgba.extend_from_slice(bytes);
        self.publish(
            index,
            Image {
                width,
                height,
                rgba,
            },
        )
    }

    fn publish(&mut self, index: usize, image: Image) -> Result<usize, DecodeError> {
        // INVARIANT: Only completed frames consume a slot or document budget.
        self.entries
            .try_reserve(1)
            .map_err(|_| DecodeError::Limit("allocation"))?;
        self.live_bytes += image.rgba.len();
        self.entries.push(Entry::Bitmap(image));
        Ok(index)
    }

    /// Keep a vector drawing beside the decoded pictures.
    pub fn insert_drawing(&mut self, drawing: Drawing) -> Option<usize> {
        let index = self.entries.len();
        (index < MAX_IMAGES).then(|| {
            self.entries.push(Entry::Drawing(Arc::new(drawing)));
            index
        })
    }

    /// The decoded pixels, unless this index names a drawing.
    pub fn get(&self, index: usize) -> Option<&Image> {
        match self.entries.get(index)? {
            Entry::Bitmap(image) => Some(image),
            Entry::Expected(..) | Entry::Drawing(_) => None,
        }
    }

    pub(crate) fn drawing(&self, index: usize) -> Option<&Drawing> {
        match self.entries.get(index)? {
            Entry::Drawing(drawing) => Some(drawing),
            Entry::Expected(..) | Entry::Bitmap(_) => None,
        }
    }

    /// The size in CSS pixels of either kind.
    pub fn size(&self, index: usize) -> Option<(f64, f64)> {
        Some(match self.entries.get(index)? {
            Entry::Expected(width, height) => (f64::from(*width), f64::from(*height)),
            Entry::Bitmap(image) => (image.width.into(), image.height.into()),
            Entry::Drawing(drawing) => drawing.size(),
        })
    }

    /// Store the layers of one box and return where they start.
    pub(crate) fn back(&mut self, layers: Vec<Backdrop>) -> Option<u32> {
        let first = self.layers.len();
        if layers.is_empty() || first + layers.len() > MAX_IMAGES {
            return None;
        }
        self.layers.extend(layers);
        Some(first as u32)
    }

    pub(crate) fn backdrop(&self, index: u32) -> Option<&Backdrop> {
        self.layers.get(index as usize)
    }
}

fn rgba_len(width: u32, height: u32, remaining_bytes: usize) -> Result<usize, DecodeError> {
    if width == 0 || height == 0 {
        return Err(DecodeError::Malformed);
    }
    // A long, thin frame could otherwise force a large scanline allocation
    // while passing the pixel budget. These axis limits also bound arithmetic.
    if width > MAX_AXIS || height > MAX_AXIS {
        return Err(DecodeError::Limit("dimensions"));
    }
    let pixels = width as usize * height as usize;
    if pixels > MAX_PIXELS {
        return Err(DecodeError::Limit("pixels"));
    }
    let bytes = pixels * 4;
    if bytes > remaining_bytes {
        return Err(DecodeError::Limit("document bytes"));
    }
    Ok(bytes)
}
