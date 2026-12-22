use super::DecodeError::{Limit, Malformed};
use super::decode;

const PATTERN: &[u8] = include_bytes!("../../../../../tests/fixtures/pattern.gif");
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const CLEAR: [u8; 4] = [0; 4];

fn malformed(bytes: &[u8]) {
    assert_eq!(decode(bytes, usize::MAX).err(), Some(Malformed));
}

#[test]
fn global_palette_and_transparency_survive_the_first_code_width_change() {
    let image = decode(PATTERN, 48).unwrap();
    assert_eq!((image.width, image.height), (4, 3));
    let expected = [
        [RED, GREEN, BLUE, CLEAR],
        [GREEN, BLUE, CLEAR, RED],
        [BLUE, CLEAR, RED, GREEN],
    ];
    assert_eq!(image.rgba, expected.as_flattened().as_flattened());
}

#[test]
fn rejects_every_truncated_prefix_and_invalid_framing() {
    for length in 0..PATTERN.len() {
        malformed(&PATTERN[..length]);
    }
    // Fixed offsets in the pinned fixture isolate the header, control
    // block, rectangle, code size, data boundary and trailer respectively.
    for (offset, value) in [
        (4, b'0'),
        (25, 0x3b),
        (27, 3),
        (31, 4),
        (32, 1),
        (33, 0),
        (34, 1),
        (36, 1),
        (38, 0),
        (40, 0),
        (43, 1),
        (43, 9),
        (44, 6),
        (50, 1),
        (51, 0),
    ] {
        let mut bytes = PATTERN.to_vec();
        bytes[offset] = value;
        malformed(&bytes);
    }
}

#[test]
fn checks_the_whole_screen_before_allocating_even_for_a_small_frame() {
    let mut bytes = PATTERN.to_vec();
    for (width, height, expected) in [
        (0u16, 3u16, Malformed),
        (16_383, 3, Limit("document bytes")),
        (16_384, 3, Limit("document bytes")),
        (16_385, 3, Limit("dimensions")),
        (4001, 4000, Limit("pixels")),
        (4000, 4000, Limit("document bytes")),
        (3999, 4000, Limit("document bytes")),
    ] {
        bytes[6..8].copy_from_slice(&width.to_le_bytes());
        bytes[8..10].copy_from_slice(&height.to_le_bytes());
        assert_eq!(decode(&bytes, 48).err(), Some(expected));
    }
    assert_eq!(decode(PATTERN, 47).err(), Some(Limit("document bytes")));
    assert_eq!(decode(PATTERN, 49).unwrap().rgba.len(), 48);
}

#[test]
fn local_palette_overrides_global_and_later_frames_cannot_repaint() {
    let mut bytes = b"GIF87a\x03\0\x02\0\x80\0\0".to_vec();
    bytes.extend([0; 6]);
    let mut frame = b",\x01\0\x01\0\x02\0\x01\0\x80".to_vec();
    frame.extend([255, 0, 0, 0, 0, 255]);
    // Clear, red, blue, end. The blue code straddles two data blocks.
    frame.extend([2, 1, 0x44, 1, 0x0a, 0]);
    bytes.extend(&frame);
    frame[10..16].fill(255);
    bytes.extend(frame);
    bytes.push(b';');
    let image = decode(&bytes, 24).unwrap();
    assert_eq!(image.rgba, [CLEAR, CLEAR, CLEAR, CLEAR, RED, BLUE].concat());
}

#[test]
fn interlace_passes_map_rows_relative_to_the_frame() {
    let mut bytes = b"GIF89a\x01\0\x0b\0\0\0\0,\0\0\x01\0\x01\0\x09\0\xc3".to_vec();
    for red in 0..16 {
        bytes.extend([red, 0, 0]);
    }
    // Each pair resets to five-bit codes, keeping row order independent of LZW growth.
    let mut packed = 0u128;
    for (i, row) in [0u128, 8, 4, 2, 6, 1, 3, 5, 7].into_iter().enumerate() {
        packed |= (16 | (row << 5)) << (10 * i);
    }
    bytes.extend([4, 12]);
    bytes.extend_from_slice(&(packed | (17 << 90)).to_le_bytes()[..12]);
    bytes.extend([0, b';']);
    let image = decode(&bytes, 44).unwrap();
    let mut expected = vec![0; 4];
    for row in 0..9 {
        expected.extend([row, 0, 0, 255]);
    }
    expected.extend(CLEAR);
    assert_eq!(image.rgba, expected);
}

#[test]
fn comments_preserve_graphic_control_but_plain_text_consumes_it() {
    let mut bytes = PATTERN.to_vec();
    bytes.splice(33..33, [0x21, 0xfe, 2, 0x2c, 0x3b, 1, 1, 0]);
    assert_eq!(&decode(&bytes, 48).unwrap().rgba[12..16], &CLEAR);
    let mut text = vec![0x21, 1, 12];
    text.extend([0; 12]);
    text.extend([1, b'a', 0]);
    bytes.splice(33..33, text);
    assert_eq!(&decode(&bytes, 48).unwrap().rgba[12..16], &[0, 0, 0, 255]);
}

#[test]
fn rejects_missing_palette_and_malformed_application_header() {
    let mut bytes = PATTERN.to_vec();
    bytes[10] &= 0x7f;
    bytes.drain(13..25);
    malformed(&bytes);

    let mut bytes = PATTERN.to_vec();
    bytes.splice(25..25, *b"!\xff\x0bNETSCAPE2.0\x03\x01\0\0\0");
    assert_eq!(
        decode(&bytes, 48).unwrap().rgba,
        decode(PATTERN, 48).unwrap().rgba
    );
    bytes[27] = 12;
    malformed(&bytes);
}
