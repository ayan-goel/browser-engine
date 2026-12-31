//! WebP through the approved decoder library (ADR 319). It is pure Rust, runs
//! inside the sealed renderer and performs no I/O of its own.
use super::{DecodeError, Expansion, Image, rgba_len};
use DecodeError::Malformed;
use image_webp::WebPDecoder;
use std::io::Cursor;

type Result<T> = std::result::Result<T, DecodeError>;

pub(super) fn is(bytes: &[u8]) -> bool {
    bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP")
}

pub(super) fn measure(bytes: &[u8]) -> Option<(u32, u32)> {
    Some(WebPDecoder::new(Cursor::new(bytes)).ok()?.dimensions())
}

pub(super) fn decode_with(
    bytes: &[u8],
    remaining: usize,
    check: impl FnOnce(usize, Expansion) -> Result<()>,
) -> Result<Image> {
    let mut decoder = WebPDecoder::new(Cursor::new(bytes)).map_err(|_| Malformed)?;
    let (width, height) = decoder.dimensions();
    // INVARIANT: Bound the frame before the library allocates anything of
    // its size. Its own ceiling then covers what it needs beside the frame.
    let size = rgba_len(width, height, remaining)?;
    check(size, Expansion::WebpPixels(size / 4))?;
    decoder.set_memory_limit(size.max(1 << 16));
    let length = decoder.output_buffer_size().ok_or(Malformed)?;
    let mut data = Vec::new();
    data.try_reserve_exact(size.max(length))
        .map_err(|_| DecodeError::Limit("allocation"))?;
    data.resize(length, 0);
    decoder.read_image(&mut data).map_err(|_| Malformed)?;
    if !decoder.has_alpha() {
        // Widen in place from the end, so no second frame is allocated.
        data.resize(size, 255);
        for i in (0..size / 4).rev() {
            data.copy_within(i * 3..i * 3 + 3, i * 4);
            data[i * 4 + 3] = 255;
        }
    }
    (data.len() == size)
        .then_some(Image {
            width,
            height,
            rgba: data,
        })
        .ok_or(Malformed)
}

/// Six lossless pixels from libwebp, one of them clear and one half clear.
#[cfg(test)]
pub(super) const PATTERN: &[u8] = &[
    82, 73, 70, 70, 62, 0, 0, 0, 87, 69, 66, 80, 86, 80, 56, 76, 50, 0, 0, 0, 47, 2, 64, 0, 16, 47,
    32, 16, 32, 136, 240, 159, 106, 67, 72, 144, 208, 253, 191, 87, 129, 0, 65, 137, 255, 74, 2,
    130, 162, 235, 150, 11, 0, 63, 57, 182, 42, 40, 72, 219, 128, 197, 221, 83, 178, 136, 254, 199,
    213, 1,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat lossy frame without transparency, from libwebp.
    const FLAT: &[u8] = &[
        82, 73, 70, 70, 62, 0, 0, 0, 87, 69, 66, 80, 86, 80, 56, 32, 50, 0, 0, 0, 208, 1, 0, 157,
        1, 42, 16, 0, 8, 0, 0, 192, 18, 37, 160, 2, 116, 186, 1, 248, 0, 3, 176, 0, 254, 247, 196,
        95, 255, 70, 31, 195, 15, 225, 135, 248, 193, 255, 246, 165, 159, 181, 44, 253, 169, 103,
        253, 166, 32, 0,
    ];

    fn decode(bytes: &[u8]) -> Result<Image> {
        decode_with(bytes, 1 << 20, |_, _| Ok(()))
    }

    #[test]
    fn both_kinds_become_straight_rgba() {
        let image = decode(PATTERN).unwrap();
        assert_eq!((image.width, image.height), (3, 2));
        assert_eq!(image.rgba[..8], [255, 0, 0, 255, 0, 255, 0, 255]);
        assert_eq!(image.rgba[16..], [0, 0, 0, 0, 10, 20, 30, 128]);
        let flat = decode(FLAT).unwrap();
        assert_eq!((flat.width, flat.height, flat.rgba.len()), (16, 8, 512));
        for pixel in flat.rgba.chunks(4) {
            assert!(pixel[0].abs_diff(200) < 6 && pixel[1].abs_diff(40) < 6);
            assert_eq!(pixel[3], 255);
        }
    }

    #[test]
    fn damage_and_refusals_never_publish_or_panic() {
        for bytes in [PATTERN, FLAT] {
            for end in 0..bytes.len() {
                let _ = decode(&bytes[..end]);
                let mut changed = bytes.to_vec();
                changed[end] ^= 0x55;
                let _ = decode(&changed);
            }
        }
        let refuse = decode_with(PATTERN, 1 << 20, |size, _| {
            assert_eq!(size, 24);
            Err(DecodeError::Limit("test"))
        });
        assert!(matches!(refuse, Err(DecodeError::Limit("test"))));
        assert!(decode_with(PATTERN, 23, |_, _| Ok(())).is_err());
    }
}
