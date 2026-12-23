mod packed;

use super::{Limit, Malformed, SIGNATURE, Unsupported, crc, decode};

fn append(bytes: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    bytes.extend((data.len() as u32).to_be_bytes());
    bytes.extend(tag);
    bytes.extend(data);
    bytes.extend(crc(tag, data).to_be_bytes());
}

fn header(width: u32, height: u32, color: u8) -> Vec<u8> {
    ihdr(width, height, 8, color, 0)
}

fn ihdr(width: u32, height: u32, depth: u8, color: u8, interlace: u8) -> Vec<u8> {
    let mut bytes = SIGNATURE.to_vec();
    let mut data = width.to_be_bytes().to_vec();
    data.extend(height.to_be_bytes());
    data.extend([depth, color, 0, 0, interlace]);
    append(&mut bytes, b"IHDR", &data);
    bytes
}

fn finish(mut bytes: Vec<u8>, rows: &[u8]) -> Vec<u8> {
    // One stored block makes the exact filter bytes visible in each test.
    // Split inside the zlib header to exercise consecutive IDAT handling.
    let len = u16::try_from(rows.len()).unwrap();
    let mut stream = vec![0x01, 1];
    stream.extend(len.to_le_bytes());
    stream.extend((!len).to_le_bytes());
    stream.extend(rows);
    let mut a = 1_u32;
    let mut b = 0_u32;
    for &byte in rows {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    stream.extend(((b << 16) | a).to_be_bytes());
    append(&mut bytes, b"IDAT", &[0x78]);
    append(&mut bytes, b"IDAT", &stream);
    append(&mut bytes, b"IEND", &[]);
    bytes
}

#[test]
fn preserves_straight_alpha_and_palette_transparency() {
    let mut indexed = header(2, 1, 3);
    append(&mut indexed, b"PLTE", &[21, 32, 43, 54, 65, 76]);
    append(&mut indexed, b"tRNS", &[0, 127]);
    let expected = [21, 32, 43, 0, 54, 65, 76, 127];
    let pixels = [0, 21, 32, 43, 0, 54, 65, 76, 127];
    for bytes in [
        finish(indexed, &[0, 0, 1]),
        finish(header(2, 1, 6), &pixels),
    ] {
        assert_eq!(decode(&bytes, 8).unwrap().rgba, expected);
    }
    let gray = finish(header(2, 1, 4), &[0, 80, 127, 51, 0]);
    assert_eq!(
        decode(&gray, 8).unwrap().rgba,
        [80, 80, 80, 127, 51, 51, 51, 0]
    );
}

#[test]
fn transparent_keys_match_every_channel() {
    let mut rgb = header(2, 1, 2);
    append(&mut rgb, b"tRNS", &[0, 1, 0, 2, 0, 3]);
    let bytes = finish(rgb, &[0, 1, 2, 3, 1, 2, 4]);
    assert_eq!(decode(&bytes, 8).unwrap().rgba, [1, 2, 3, 0, 1, 2, 4, 255]);
    let mut gray = header(1, 1, 0);
    append(&mut gray, b"tRNS", &[0, 5]);
    assert_eq!(
        decode(&finish(gray, &[0, 5]), 4).unwrap().rgba,
        [5, 5, 5, 0]
    );
}

#[test]
fn all_filters_reconstruct_modulo_256() {
    // Reconstruct a known grayscale grid. The average at (1,3) rounds down
    // and Paeth at (1,4) selects the upper-left sample.
    let rows = [0, 4, 7, 1, 250, 10, 2, 10, 7, 3, 10, 8, 4, 252, 5];
    let image = decode(&finish(header(2, 5, 0), &rows), 40).unwrap();
    let levels: Vec<_> = image.rgba.iter().step_by(4).copied().collect();
    assert_eq!(levels, [4, 7, 250, 4, 4, 11, 12, 19, 8, 17]);
}

#[test]
fn invalid_chunks_and_colors_fail_before_exposing_pixels() {
    for (tag, error) in [
        (b"acTL", Unsupported),
        (b"ABCD", Unsupported),
        (b"abcD", Malformed),
        (b"PLTE", Malformed),
        (b"IHDR", Malformed),
        (b"IEND", Malformed),
    ] {
        let mut bytes = header(1, 1, 0);
        append(&mut bytes, tag, &[]);
        assert_eq!(decode(&finish(bytes, &[0, 1]), 4).err(), Some(error));
    }
    let mut split = header(1, 1, 0);
    append(&mut split, b"IDAT", &[]);
    append(&mut split, b"tEXt", b"X\0text");
    let mut indexed = header(1, 1, 3);
    append(&mut indexed, b"PLTE", &[1, 2, 3]);
    let mut trailing = finish(header(1, 1, 0), &[0, 1]);
    trailing.push(0);
    for bytes in [
        trailing,
        finish(split, &[0, 1]),
        finish(indexed, &[0, 1]),
        finish(header(1, 1, 3), &[0, 0]),
        finish(header(1, 1, 0), &[5, 1]),
        finish(header(1, 1, 0), &[0, 1, 2]),
        finish(header(1, 1, 0), &[0]),
    ] {
        assert_eq!(decode(&bytes, 4).err(), Some(Malformed));
    }
}

#[test]
fn rejects_oversized_headers_before_reading_pixels() {
    // Headers without image data distinguish early rejection from a
    // malformed stream error after attempting to collect pixels.
    let bytes = header(4001, 4000, 0);
    assert_eq!(decode(&bytes, 128 << 20).err(), Some(Limit("pixels")));
    let bytes = header(4000, 4000, 6);
    assert_eq!(
        decode(&bytes, 63_999_999).err(),
        Some(Limit("document bytes"))
    );
    assert_eq!(decode(&bytes, 64_000_000).err(), Some(Malformed));
    let mut bad_length = header(1, 1, 0);
    bad_length[8..12].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(decode(&bad_length, 4).err(), Some(Malformed));
}
