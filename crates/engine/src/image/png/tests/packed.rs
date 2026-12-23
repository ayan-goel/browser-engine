use super::{Limit, Malformed, Unsupported, append, decode, finish, ihdr};
use crate::image::{Expansion, Images};

#[test]
fn gray_keys_compare_before_scaling_and_ignore_low_padding() {
    for (depth, key, transparent, rows, levels) in [
        (1, 1, 255, &[0, 0x5f, 0, 0xaf][..], [0, 255, 0, 255, 0, 255]),
        (2, 2, 170, &[0, 0x1b, 0, 0xe7], [0, 85, 170, 255, 170, 85]),
        (
            4,
            7,
            119,
            &[0, 0x17, 0xff, 0, 0x70, 0x8f],
            [17, 119, 255, 119, 0, 136],
        ),
    ] {
        let mut gray = ihdr(3, 2, depth, 0, 0);
        append(&mut gray, b"tRNS", &[0, key]);
        let image = decode(&finish(gray, rows), 24).unwrap();
        assert_eq!((image.width, image.height), (3, 2));
        let expected = levels.map(|v| [v, v, v, if v == transparent { 0 } else { 255 }]);
        assert_eq!(image.rgba, expected.as_flattened());
    }
}

#[test]
fn predictors_use_whole_bytes_including_prior_padding() {
    // Unfiltered byte pairs are 1b 7f, e4 bf, 55 40, aa c0 and 12 3f.
    // The Up filter needs all six low bits of bf to carry into the top
    // two bits in the third row, even though only five pixels are visible.
    let rows = [
        0, 0x1b, 0x7f, 1, 0xe4, 0xdb, 2, 0x71, 0x81, 3, 0x80, 0x4b, 4, 0x68, 0x2d,
    ];
    let frame = decode(&finish(ihdr(5, 5, 2, 0, 0), &rows), 100).unwrap();
    let samples = [
        [0, 1, 2, 3, 1],
        [3, 2, 1, 0, 2],
        [1, 1, 1, 1, 1],
        [2, 2, 2, 2, 3],
        [0, 1, 0, 2, 0],
    ];
    assert_eq!(
        frame.rgba,
        samples
            .as_flattened()
            .iter()
            .flat_map(|&v| {
                let level = v * 85;
                [level, level, level, 255]
            })
            .collect::<Vec<_>>()
    );
}

const PALETTE: &[u8] = &[10, 20, 30, 40, 50, 60, 70, 80, 90];

#[test]
fn palette_indices_are_unscaled_and_missing_alpha_is_opaque() {
    let first = [10, 20, 30, 0];
    let second = [40, 50, 60, 127];
    let third = [70, 80, 90, 255];
    for (depth, rows, pixels) in [
        (1, &[0, 0xbf][..], [second, first, second]),
        (2, &[0, 0x87], [third, first, second]),
        (4, &[1, 0x12, 0xfd], [second, third, first]),
    ] {
        let mut bytes = ihdr(3, 1, depth, 3, 0);
        let len = if depth == 1 { 6 } else { 9 };
        append(&mut bytes, b"PLTE", &PALETTE[..len]);
        append(&mut bytes, b"tRNS", &[0, 127]);
        assert_eq!(
            decode(&finish(bytes, rows), 12).unwrap().rgba,
            pixels.as_flattened()
        );
    }
}

#[test]
fn palette_and_transparency_must_fit_the_source_format() {
    for depth in [1, 2, 4] {
        let gray = ihdr(1, 1, depth, 0, 0);
        let indexed = ihdr(1, 1, depth, 3, 0);
        let mut single = indexed.clone();
        append(&mut single, b"PLTE", &PALETTE[..3]);
        let mut transparent = single.clone();
        append(&mut transparent, b"tRNS", &[0]);
        let mut late = single.clone();
        append(&mut late, b"IDAT", &[]);
        for (mut bytes, tag, data) in [
            (gray.clone(), b"PLTE", &PALETTE[..3]),
            (gray.clone(), b"tRNS", &[0, 1 << depth]),
            (gray, b"tRNS", &[1, 0]),
            (indexed.clone(), b"PLTE", &vec![0; 3 * ((1 << depth) + 1)]),
            (indexed.clone(), b"tRNS", &[0]),
            (single.clone(), b"PLTE", &PALETTE[..3]),
            (single.clone(), b"tRNS", &[]),
            (single.clone(), b"tRNS", &[0, 1]),
            (transparent, b"tRNS", &[0]),
            (late, b"tRNS", &[0]),
        ] {
            append(&mut bytes, tag, data);
            assert_eq!(decode(&finish(bytes, &[0, 0]), 4).err(), Some(Malformed));
        }
        for bytes in [indexed, single] {
            assert_eq!(decode(&finish(bytes, &[0, 0xff]), 4).err(), Some(Malformed));
        }
    }
}

#[test]
fn packed_rows_are_exact_and_failures_leave_the_store_intact() {
    let header = ihdr(9, 2, 1, 0, 0);
    let mut images = Images::default();
    let valid = finish(header.clone(), &[0, 0xff, 0xff, 0, 0, 0]);
    assert_eq!(images.decode(&valid), Ok(0));
    for rows in [
        &[0, 0, 0, 0, 0][..],
        &[0, 0, 0, 0, 0, 0, 0],
        &[0, 0, 0, 5, 0, 0],
    ] {
        assert_eq!(images.decode(&finish(header.clone(), rows)), Err(Malformed));
    }
    assert_eq!(images.get(0).unwrap().rgba[..36], [255; 36]);
    assert_eq!(images.decode(&valid), Ok(1));
    assert_eq!(images.live_bytes, 144);
    assert_eq!(decode(&valid, 71).err(), Some(Limit("document bytes")));
    for remaining in [72, 73] {
        assert_eq!(decode(&valid, remaining).unwrap().rgba.len(), 72);
    }
}

#[test]
fn only_supported_headers_reach_packed_work_admission() {
    let mut images = Images::default();
    for (width, height, error) in [
        (0, 1, Malformed),
        (1, 0, Malformed),
        (16385, 1, Limit("dimensions")),
        (1, u32::MAX, Limit("dimensions")),
        (1206, 13267, Limit("pixels")),
    ] {
        let header = ihdr(width, height, 1, 0, 0);
        assert_eq!(images.decode_if(&header, |_, _| panic!()), Err(error));
    }
    for (depth, color, interlace) in [
        (1, 2, 0),
        (2, 4, 0),
        (4, 6, 0),
        (0, 0, 0),
        (3, 3, 0),
        (16, 0, 0),
        (16, 3, 0),
        (1, 0, 1),
        (4, 3, 1),
    ] {
        let header = ihdr(1, 1, depth, color, interlace);
        assert_eq!(images.decode_if(&header, |_, _| panic!()), Err(Unsupported));
    }
    // Header-only input distinguishes an early refusal from a later chunk error.
    for (width, height, depth, row_bytes) in [
        (16383, 1, 1, 2048),
        (16384, 1, 1, 2048),
        (1, 16384, 4, 1),
        (3999, 4001, 2, 1000),
        (4000, 4000, 1, 500),
        (5, 2, 4, 3),
    ] {
        let header = ihdr(width, height, depth, 3, 0);
        assert_eq!(
            images.decode_if(&header, |pixels, work| {
                assert_eq!(pixels, (width * height) as usize);
                assert_eq!(
                    work,
                    Expansion::PngFilteredBytes((1 + row_bytes) * height as usize)
                );
                false
            }),
            Err(Limit("decode work"))
        );
    }
    assert_eq!(images.live_bytes, 0);
}
