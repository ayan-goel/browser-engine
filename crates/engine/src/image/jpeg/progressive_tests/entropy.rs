use super::super::{DecodeError::*, decode, decode_with};
use super::{flat, marker_offsets, replace, scan};

#[test]
fn bad_padding_and_out_of_band_runs_are_local_failures() {
    let bytes = flat(1, 1, 2);
    let starts = marker_offsets(&bytes, 0xda);
    for (index, data) in [(0, 0x3e), (1, 0x3e), (1, 0xaa)] {
        let mut bad = bytes.clone();
        bad[starts[index] + 10] = data;
        assert_eq!(decode(&bad, 132).err(), Some(Malformed));
    }
    let mut run = bytes.clone();
    // EOBRUN with one additional bit covers two blocks in a one-block scan.
    replace(&mut run, 0xc4, 41, 0x10);
    run[starts[1] + 10] = 0x1f;
    assert_eq!(decode(&run, 132).err(), Some(Malformed));
    let mut restart = bytes;
    replace(&mut restart, 0xdd, 5, 1);
    assert_eq!(decode(&restart, 132).err(), Some(Unsupported));
}

#[test]
fn eob_runs_are_progressive_only_even_with_early_huffman_tables() {
    let mut bytes = flat(16, 1, 2);
    let starts = marker_offsets(&bytes, 0xda);
    bytes[starts[0] + 10] = 0x0f;
    replace(&mut bytes, 0xc4, 41, 0x10);
    bytes[starts[1] + 10] = 0x1f;
    assert_eq!(
        decode(&bytes, 320).unwrap().rgba,
        [128, 128, 128, 255].repeat(16)
    );
    let mut baseline = scan(1, 1, None, 0, &[0x0f]);
    replace(&mut baseline, 0xc4, 41, 0x10);
    assert_eq!(decode(&baseline, 4).err(), Some(Malformed));
}

#[test]
fn excessive_dc_refinement_cannot_escape_coefficient_precision() {
    let mut bytes = flat(1, 1, 2);
    let starts = marker_offsets(&bytes, 0xda);
    bytes[starts[0] + 9] = 11;
    let mut refinements = Vec::new();
    for high in (1..=11).rev() {
        // A set first correction would take a zero DC up to +1024.
        refinements.extend([255, 218, 0, 8, 1, 1, 0, 0, 0, (high << 4) | (high - 1)]);
        if high == 11 {
            refinements.extend([255, 0]);
        } else {
            refinements.push(127);
        }
    }
    bytes.splice(starts[1]..starts[1], refinements);
    assert_eq!(decode(&bytes, 132).err(), Some(Malformed));
}

#[test]
fn refinement_corrects_both_signs_across_an_eob_run() {
    let mut bytes = flat(16, 1, 2);
    let starts = marker_offsets(&bytes, 0xda);
    bytes[starts[0] + 10] = 0x0f;
    bytes[starts[1] + 9] = 1;
    // First AC values are +8 and -8 at bit one. The 10 code now
    // selects a two-block EOB run, followed by two correction bits.
    replace(&mut bytes, 0xc4, 43, 0x10);
    bytes.truncate(starts[1] + 10);
    bytes.extend([
        0x60, 0x5c, 255, 218, 0, 8, 1, 1, 0, 1, 63, 0x10, 0x9f, 255, 217,
    ]);
    let image = decode(&bytes, 320).unwrap();
    // 17 times quantizer 8 at the first horizontal frequency rounds
    // to a displacement of 24 at either edge, with opposite signs.
    for (x, value) in [(0, 152), (7, 104), (8, 104), (15, 152)] {
        assert_eq!(&image.rgba[x * 4..x * 4 + 4], [value, value, value, 255]);
    }
    let end = bytes.len();
    bytes[end - 3] = 0x5f; // Size four is illegal in a refinement scan.
    assert_eq!(decode(&bytes, 320).err(), Some(Malformed));
}

#[test]
fn excessive_predictors_and_surplus_entropy_are_rejected_after_admission() {
    let mut bytes = flat(1, 1, 2);
    let starts = marker_offsets(&bytes, 0xda);
    let dc = starts[0] + 10;
    for data in [[0x3f, 0x00], [0xa0, 0x07]] {
        // The second input uses category 11 with magnitude +1024.
        bytes.splice(dc..starts[1], data);
        let mut admitted = false;
        let result = decode_with(&bytes, 132, |_, _| {
            admitted = true;
            Ok(())
        });
        assert!(admitted);
        assert_eq!(result.err(), Some(Malformed));
        bytes.remove(dc + 1);
    }
}
