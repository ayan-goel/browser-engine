mod entropy;

use super::samples::{replace, scan};
use super::{DecodeError::*, Expansion, decode, decode_with};
use crate::image::Images;

const GRAY: &[u8] = include_bytes!("fixtures/gray.jpg");
const COLOR: &[u8] = include_bytes!("fixtures/color.jpg");
const SUBSAMPLED: &[u8] = include_bytes!("fixtures/subsampled.jpg");
const SIZE: usize = 19 * 17 * 4;

#[test]
fn all_pixels_match_sequential_encodings_including_partial_units() {
    // The encoder received identical synthetic pixels, quality and sampling.
    // Baseline uses the same integer IDCT and nearest chroma expansion.
    for (bytes, baseline, corner, blocks) in [
        (
            GRAY,
            include_bytes!("fixtures/gray-baseline.jpg").as_slice(),
            [4, 4, 4, 255],
            63,
        ),
        (
            COLOR,
            include_bytes!("fixtures/color-baseline.jpg").as_slice(),
            [4, 0, 18, 255],
            153,
        ),
        (
            SUBSAMPLED,
            include_bytes!("fixtures/subsampled-baseline.jpg").as_slice(),
            [4, 0, 94, 255],
            124,
        ),
    ] {
        let expected = decode(baseline, SIZE).unwrap();
        let image = decode_with(bytes, 8192, |size, work| {
            assert_eq!(size, SIZE);
            assert_eq!(work, Expansion::JpegBlocks(blocks));
            Ok(())
        })
        .unwrap();
        assert_eq!((image.width, image.height), (19, 17));
        assert_eq!(&image.rgba[..4], corner);
        assert_eq!(image.rgba, expected.rgba);
    }
}

fn marker_offsets(bytes: &[u8], tag: u8) -> Vec<usize> {
    bytes
        .windows(2)
        .enumerate()
        .filter_map(|(i, p)| (p == [255, tag]).then_some(i))
        .collect()
}

#[test]
fn invalid_progression_never_reaches_admission() {
    let starts = marker_offsets(COLOR, 0xda);
    for (index, offset, value) in [
        (0, 4, 2),
        (0, 7, 1),
        (0, 6, 1),
        (0, 13, 14),
        (1, 5, 4),
        (1, 6, 0x10),
        (1, 7, 0),
        (1, 8, 64),
        (4, 7, 5),
        (4, 7, 7),
        (5, 9, 0x10),
        (5, 9, 0x20),
        (6, 8, 0x10),
        (8, 9, 0),
        (9, 8, 62),
    ] {
        let mut bad = COLOR.to_vec();
        bad[starts[index] + offset] = value;
        assert!(decode_with(&bad, 8192, |_, _| panic!("scan {index}")).is_err());
    }
    let mut other = COLOR.to_vec();
    replace(&mut other, 0xc2, 11, 0x21);
    assert_eq!(decode(&other, 8192).err(), Some(Unsupported));
}

#[test]
fn incomplete_frames_leave_earlier_pixels_and_slot_intact() {
    let mut store = Images::default();
    assert_eq!(store.decode(GRAY), Ok(0));
    for end in 0..SUBSAMPLED.len() {
        assert!(store.decode(&SUBSAMPLED[..end]).is_err(), "prefix {end}");
    }
    let mut extra = SUBSAMPLED.to_vec();
    extra.push(0);
    assert_eq!(store.decode(&extra), Err(Malformed));
    assert_eq!(store.decode(COLOR), Ok(1));
    assert_eq!(store.get(0).unwrap().rgba, decode(GRAY, 8192).unwrap().rgba);
}

// Divide the 63 AC positions into separate initial scans. The two-bit
// zero code means DC category zero or EOB, followed by six pad bits.
fn flat(width: u16, height: u16, scans: u8) -> Vec<u8> {
    let mut bytes = scan(width, height, None, 0, &[]);
    replace(&mut bytes, 0xc0, 1, 0xc2);
    bytes.truncate(marker_offsets(&bytes, 0xda)[0]);
    for start in 0..scans {
        let end = if start + 1 == scans { 63 } else { start };
        bytes.extend([255, 218, 0, 8, 1, 1, 0, start, end, 0, 0x3f]);
    }
    bytes.extend([255, 217]);
    bytes
}

#[test]
fn bound_scans_storage_and_cumulative_work_before_expansion() {
    for count in [15, 16] {
        assert_eq!(
            decode(&flat(1, 1, count), 132).unwrap().rgba,
            [128, 128, 128, 255]
        );
    }
    assert_eq!(
        decode(&flat(1, 1, 17), 132).err(),
        Some(Limit("JPEG scans"))
    );
    let flat_one = flat(1, 1, 2);
    assert_eq!(decode(&flat_one, 131).err(), Some(Limit("document bytes")));
    for budget in [132, 133] {
        assert!(decode(&flat_one, budget).is_ok());
    }
    // Stop at admission so large boundary controls require no large buffers.
    for (columns, scans, expected) in [
        (511, 8, "decode work"),
        (512, 8, "decode work"),
        (513, 8, "JPEG blocks"),
        (512, 7, "decode work"),
        (512, 9, "JPEG scan work"),
    ] {
        let bytes = flat(columns * 8, 2048, scans);
        let result = decode_with(&bytes, usize::MAX, |_, cost| {
            assert_eq!(
                cost,
                Expansion::JpegBlocks(usize::from(columns) * 256 * (1 + usize::from(scans)))
            );
            Err(Limit("decode work"))
        });
        assert_eq!(result.err(), Some(Limit(expected)));
    }
}
