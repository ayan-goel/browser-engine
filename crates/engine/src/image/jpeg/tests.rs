use super::samples::{replace, scan};
use super::{DecodeError::*, Image, decode};

const PATTERN: &[u8] = include_bytes!("../../../../../tests/fixtures/pattern.jpg");

fn pixel(image: &Image, x: usize, y: usize) -> &[u8] {
    let start = (y * image.width as usize + x) * 4;
    &image.rgba[start..start + 4]
}

#[test]
fn fixture_matches_reference_bands_and_edges() {
    let image = decode(PATTERN, 21600).unwrap();
    assert_eq!((image.width, image.height), (90, 60));
    // Pillow 10.2.0 agrees except on row 19. Direct cosine evaluation
    // of Cr terms [-48, -290, 0, 100, 0, -70, 0, 60] gives 81.48575
    // there, so round to 81 instead of Pillow's 82.
    for y in 0..60 {
        let expected = match y {
            18 => [31, 118, 138, 255],
            19 => [28, 119, 138, 255],
            0..=17 => [30, 118, 138, 255],
            20 => [250, 200, 79, 255],
            21 => [247, 201, 79, 255],
            22..=39 => [249, 200, 79, 255],
            _ => [239, 105, 68, 255],
        };
        for x in 0..90 {
            assert_eq!(pixel(&image, x, y), expected, "at {x}, {y}");
        }
    }
}

#[test]
fn grayscale_horizontal_ac_uses_zigzag_quantizer_and_inverse_cosine() {
    // DC zero, first AC +8 scaled by 8, end-of-block and six pad bits.
    let bytes = scan(8, 1, None, 0, &[0x18, 0x3f]);
    let image = decode(&bytes, 32).unwrap();
    for (x, v) in [139, 137, 134, 130, 126, 122, 119, 117]
        .into_iter()
        .enumerate()
    {
        assert_eq!(pixel(&image, x, 0), [v, v, v, 255]);
    }
}

#[test]
fn subsampling_tracks_independent_predictors_and_crops_padded_blocks() {
    let data = [0x60, 0x60, 0x60, 0x60, 0x60, 0x5c].repeat(4);
    let image = decode(&scan(17, 17, Some(0x22), 0, &data), 1156).unwrap();
    assert_eq!(image.rgba.len(), 1156);
    assert_eq!(pixel(&image, 0, 0), [128, 129, 131, 255]);
    assert_eq!(pixel(&image, 8, 0), [129, 130, 132, 255]);
    assert_eq!(pixel(&image, 0, 8), [130, 131, 133, 255]);
    assert_eq!(pixel(&image, 15, 15), [131, 132, 134, 255]);
    assert_eq!(pixel(&image, 16, 16), [135, 142, 148, 255]);
    let bytes = scan(9, 1, Some(0x21), 0, &[0x60, 0x60, 0x60, 0x5c]);
    assert_eq!(
        pixel(&decode(&bytes, 36).unwrap(), 8, 0),
        [129, 130, 132, 255]
    );
}

#[test]
fn restarts_require_order_and_reset_dc() {
    let mut bytes = scan(17, 1, None, 1, &[0x60, 255, 208, 0x60, 255, 209, 0x60]);
    assert_eq!(
        decode(&bytes, 68).unwrap().rgba,
        [129, 129, 129, 255].repeat(17)
    );
    let pos = bytes.len() - 4;
    bytes[pos] = 208;
    assert_eq!(decode(&bytes, 68).err(), Some(Malformed));
}

#[test]
fn budgets_apply_before_decoding_or_allocating() {
    for (w, h, err) in [
        (0, 1, Malformed),
        (16385, 1, Limit("dimensions")),
        (4001, 4000, Limit("pixels")),
    ] {
        assert_eq!(
            decode(&scan(w, h, None, 0, &[]), usize::MAX).err(),
            Some(err)
        );
    }
    // A zero remaining budget distinguishes accepted dimensions from
    // over-limit headers without allocating a full 16-million-pixel image.
    for (w, h) in [(16383, 1), (16384, 1), (3999, 4000), (4000, 4000)] {
        assert_eq!(
            decode(&scan(w, h, None, 0, &[]), 0).err(),
            Some(Limit("document bytes"))
        );
    }
    let bytes = scan(1, 1, None, 0, &[0x0f]);
    assert_eq!(decode(&bytes, 3).err(), Some(Limit("document bytes")));
    for budget in [4, 5] {
        assert_eq!(decode(&bytes, budget).unwrap().rgba, [128, 128, 128, 255]);
    }
}

#[test]
fn truncation_never_returns_a_partial_image() {
    let mut bytes = scan(1, 1, None, 0, &[0x60]);
    for end in 0..bytes.len() {
        assert!(decode(&bytes[..end], 4).is_err(), "offset {end}");
    }
    bytes.push(0);
    assert_eq!(decode(&bytes, 4).err(), Some(Malformed));
}

#[test]
fn malformed_entropy_rejects_bad_padding_runs_predictors_and_markers() {
    for data in [
        &[0x00][..],
        &[0x2a, 0xbf],
        &[0xbf, 0xf9],
        &[255, 208],
        &[255, 0],
    ] {
        assert_eq!(decode(&scan(1, 1, None, 0, data), 4).err(), Some(Malformed));
    }
}

#[test]
fn rejects_bad_tables_references_and_nonbaseline_modes() {
    let bytes = scan(1, 1, None, 0, &[0x60]);
    for (tag, offset, replacement, error) in [
        (0xdb, 5, 0, Malformed),
        (0xc4, 6, 4, Malformed),
        (0xc4, 21, 12, Malformed),
        (0xc0, 12, 3, Malformed),
        (0xda, 6, 0x11, Malformed),
        (0xc0, 1, 0xc2, Unsupported),
    ] {
        let mut bad = bytes.clone();
        replace(&mut bad, tag, offset, replacement);
        assert_eq!(decode(&bad, 4).err(), Some(error), "tag {tag:x}");
    }
    let bad = scan(1, 1, Some(0x44), 0, &[0x60]);
    assert_eq!(decode(&bad, 4).err(), Some(Unsupported));
}

#[test]
fn chroma_uses_one_sample_for_each_two_by_two_patch() {
    // Four flat luma blocks. The first AC in Cb varies horizontally,
    // the second in Cr vertically. Give both a quantizer of eight.
    let mut bytes = scan(16, 16, Some(0x22), 0, &[0, 0, 0x18, 0x0a, 0x0f]);
    replace(&mut bytes, 0xdb, 7, 8);
    replace(&mut bytes, 0xc4, 43, 0x14);
    let image = decode(&bytes, 1024).unwrap();
    for y in 0..2 {
        for x in 0..2 {
            assert_eq!(pixel(&image, x, y), [143, 116, 147, 255]);
        }
    }
    assert_eq!(pixel(&image, 2, 0), [143, 117, 144, 255]);
    assert_eq!(pixel(&image, 0, 2), [141, 118, 147, 255]);
}

#[test]
fn stuffed_byte_inside_large_ac_is_data_and_samples_clip() {
    // DC zero and AC values +8, +8, +1023. The last amplitude starts
    // on a byte boundary and its first eight ones require stuffing.
    let mut bytes = scan(8, 8, None, 0, &[0x18, 0x62, 0xff, 0x00, 0xcf]);
    replace(&mut bytes, 0xc4, 43, 10);
    let image = decode(&bytes, 256).unwrap();
    assert_eq!(pixel(&image, 0, 0), [255; 4]);
    assert_eq!(pixel(&image, 7, 1), [187, 187, 187, 255]);
    assert_eq!(pixel(&image, 0, 3), [0, 0, 0, 255]);
}

#[test]
fn adobe_rgb_is_not_treated_as_ycbcr() {
    let mut bytes = scan(1, 1, Some(0x11), 0, &[0x60; 3]);
    bytes.splice(2..2, *b"\xff\xee\x00\x0eAdobe\x00d\0\0\0\0\0");
    assert_eq!(decode(&bytes, 4).err(), Some(Unsupported));
}
