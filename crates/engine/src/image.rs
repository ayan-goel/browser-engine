//! Document-owned raster images for the bundled reader.
#![forbid(unsafe_code)]

mod gif;
#[cfg(not(target_arch = "wasm32"))]
pub use gif::sequence::{GifSelection, gif_frame};
mod jpeg;
mod png;
#[cfg(test)]
mod tests;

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

/// Indices are valid only in the owning document. Drop the store on replacement.
#[derive(Clone, Default)]
pub struct Images {
    entries: Vec<Image>,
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
        // Bound input work before parsing. Tiny images also need a slot limit
        // because their metadata can outweigh the pixels.
        if bytes.len() > MAX_ENCODED {
            return Err(DecodeError::Limit("encoded bytes"));
        }
        let index = self.entries.len();
        if index >= MAX_IMAGES {
            return Err(DecodeError::Limit("image count"));
        }
        let remaining = MAX_LIVE - self.live_bytes;
        let check = |rgba_bytes: usize, expansion| {
            admit(rgba_bytes / 4, expansion)
                .then_some(())
                .ok_or(DecodeError::Limit("decode work"))
        };
        let image = if bytes.starts_with(png::SIGNATURE) {
            png::decode_with(bytes, remaining, check)?
        } else if bytes.starts_with(jpeg::SIGNATURE) {
            jpeg::decode_with(bytes, remaining, check)?
        } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
            gif::decode_with(bytes, remaining, check)?
        } else {
            return Err(DecodeError::Unsupported);
        };

        self.publish(index, image)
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
        self.entries.push(image);
        Ok(index)
    }

    pub fn get(&self, index: usize) -> Option<&Image> {
        self.entries.get(index)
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
