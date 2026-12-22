use super::{DecodeError::Malformed, decode};

// Pack explicit code widths so these test vectors never infer transitions
// with the decoder's own dictionary logic.
fn image(width: u16, minimum: u8, codes: &[(u16, usize)]) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend(width.to_le_bytes());
    bytes.extend([1, 0, 0x80, 0, 0, 255, 0, 0, 0, 0, 255, b',', 0, 0, 0, 0]);
    bytes.extend(width.to_le_bytes());
    bytes.extend([1, 0, 0, minimum]);

    let mut data = vec![0u8; codes.iter().map(|c| c.1).sum::<usize>().div_ceil(8)];
    let mut bit = 0;
    for &(code, size) in codes {
        for i in 0..size {
            data[bit / 8] |= (((code >> i) & 1) as u8) << (bit % 8);
            bit += 1;
        }
    }
    for block in data.chunks(255) {
        bytes.push(block.len() as u8);
        bytes.extend(block);
    }
    bytes.extend([0, b';']);
    bytes
}

#[test]
fn next_free_code_repeats_previous_phrase_and_its_first_byte() {
    // R, B, RB, RBR. The final phrase has no stored dictionary entry yet.
    let bytes = image(7, 2, &[(4, 3), (0, 3), (1, 3), (6, 3), (8, 4), (5, 4)]);
    let pixels = decode(&bytes, 28).unwrap().rgba;
    let red = [255, 0, 0, 255];
    let blue = [0, 0, 255, 255];
    assert_eq!(pixels, [red, blue, red, blue, red, blue, red].concat());
}

#[test]
fn full_dictionary_remains_readable_until_a_clear_code() {
    let mut codes = vec![(256, 9)];
    for (count, bits) in [(255, 9), (512, 10), (1024, 11), (2048, 12)] {
        codes.extend(std::iter::repeat_n((0, bits), count));
    }
    codes.extend([(1, 12), (4095, 12), (256, 12), (1, 9), (257, 9)]);
    let bytes = image(3843, 8, &codes);
    let pixels = decode(&bytes, 3843 * 4).unwrap().rgba;
    let mut expected = [255, 0, 0, 255].repeat(3839);
    expected.extend([
        0, 0, 255, 255, 255, 0, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255,
    ]);
    assert_eq!(pixels, expected);
}

#[test]
fn rejects_invalid_codes_palette_indices_and_wrong_output_lengths() {
    for codes in [
        &[4, 6, 5][..],
        &[4, 0, 7, 5],
        &[4, 2, 5],
        &[4, 5],
        &[4, 0],
        &[4, 0, 1, 5],
        &[4, 0, 6, 5],
    ] {
        let stream: Vec<_> = codes.iter().map(|&c| (c, 3)).collect();
        assert_eq!(decode(&image(1, 2, &stream), 4).err(), Some(Malformed));
    }
}

#[test]
fn clear_invalidates_prior_entries_before_the_next_literal() {
    // Before the clear, code 6 means red followed by blue. Reusing that
    // entry after a reset would otherwise fill the frame exactly.
    let codes = [(4, 3), (0, 3), (1, 3), (4, 3), (6, 3), (5, 3)];
    assert_eq!(decode(&image(4, 2, &codes), 16).err(), Some(Malformed));
}
