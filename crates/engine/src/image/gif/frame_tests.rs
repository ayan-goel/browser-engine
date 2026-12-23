use crate::image::{
    DecodeError::{Limit, Malformed, Unsupported},
    Expansion, GifSelection,
    GifSelection::*,
    Images, gif_frame,
};

mod limits;
mod validation;

const R: [u8; 4] = [255, 0, 0, 255];
const G: [u8; 4] = [0, 255, 0, 255];
const B: [u8; 4] = [0, 0, 255, 255];
const W: [u8; 4] = [255; 4];
const CLEAR: [u8; 4] = [0; 4];

// Authored GIF89a blocks. Each literal is preceded by a clear code so
// the packed three-bit codes are independent of dictionary growth.
const HEADER: &[u8] = b"GIF89a\x03\0\x02\0\x81\x02\0\
    \xff\0\0\0\xff\0\0\0\xff\xff\xff\xff";
const STRIPES: &[u8] = b",\0\0\0\0\x03\0\x02\0\0\x02\x05\x04\x43\x11\x0c\x55\0";
const GREEN: &[u8] = b",\0\0\0\0\x01\0\x01\0\0\x02\x02\x4c\x01\0";
const LOCAL: &[u8] = b",\x01\0\x01\0\x02\0\x01\0\x80\xff\xff\xff\xff\0\0\x02\x01\x04\x01\x53\0";
const LOOP: &[u8] = b"!\xff\x0bNETSCAPE2.0\x03\x01\x01\0\0";

fn control(flags: u8, delay: u16) -> [u8; 8] {
    let [lo, hi] = delay.to_le_bytes();
    [b'!', 0xf9, 4, flags, lo, hi, 1, 0]
}

fn expect(bytes: &[u8], selection: GifSelection, pixels: [[u8; 4]; 6]) {
    let image = gif_frame(bytes, selection).unwrap().unwrap();
    assert_eq!((image.width, image.height), (3, 2));
    assert_eq!(image.rgba, pixels.as_flattened(), "{selection:?}");
}

#[test]
fn control_applies_once_and_disposal_follows_the_displayed_frame() {
    for (flags, restored) in [
        (0, [W, R]),
        (4, [W, R]),
        (5, [W, B]),
        (8, [B, B]),
        (9, [CLEAR, CLEAR]),
        (12, [G, B]),
        (13, [G, B]),
    ] {
        let bytes = [
            HEADER,
            STRIPES,
            &control(flags, 3),
            b"!\xfe\x02,;\0",
            LOCAL,
            GREEN,
            b";",
        ]
        .concat();
        expect(&bytes, Index(0), [R, G, B, R, G, B]);
        let last = if flags & 1 == 1 { B } else { R };
        expect(&bytes, Index(1), [R, G, B, R, W, last]);
        expect(&bytes, Index(2), [G, G, B, R, restored[0], restored[1]]);
        assert!(gif_frame(&bytes, Index(3)).unwrap().is_none());
    }
}

#[test]
fn later_interlace_passes_use_the_local_origin_without_a_global_table() {
    let bytes = b"GIF87a\x01\0\x0b\0\0\0\0\
        ,\0\0\0\0\x01\0\x01\0\x80\xff\xff\xff\0\0\0\x02\x02\x44\x01\0\
        ,\0\0\x01\0\x01\0\x09\0\xc0\xff\0\0\0\xff\0\x02\x08\x04\x43\x30\x04\xc3\x10\x4c\x01\0;";
    // The input rows are 0,8,4,2,6,1,3,5,7 with indices 010101101.
    let image = gif_frame(bytes, Index(1)).unwrap().unwrap();
    assert_eq!((image.width, image.height), (1, 11));
    assert_eq!(image.rgba, [W, R, G, G, G, R, R, R, G, G, CLEAR].concat());
}

#[test]
fn time_uses_half_open_delays_and_resets_the_canvas_on_repeat() {
    let mut bytes = [
        HEADER,
        LOOP,
        &control(4, 2),
        GREEN,
        &control(8, 3),
        LOCAL,
        b";",
    ]
    .concat();
    let first = [G, CLEAR, CLEAR, CLEAR, CLEAR, CLEAR];
    let second = [G, CLEAR, CLEAR, CLEAR, W, R];
    for t in [0, 1, 5, 6] {
        expect(&bytes, Centiseconds(t), first);
    }
    for t in [2, 4, 7, 9, 10, u64::MAX] {
        expect(&bytes, Centiseconds(t), second);
    }
    bytes[HEADER.len() + 16] = 0;
    expect(&bytes, Centiseconds(u64::MAX), first);
    expect(&bytes, Centiseconds(u64::MAX - 1), second);
    bytes.drain(HEADER.len()..HEADER.len() + LOOP.len());
    expect(&bytes, Centiseconds(5), second);
}

#[test]
fn missing_and_zero_delays_take_one_tick_and_maximum_delay_stays_unsigned() {
    let bytes = [
        HEADER,
        GREEN,
        &control(0, 0),
        LOCAL,
        &control(4, u16::MAX),
        STRIPES,
        GREEN,
        b";",
    ]
    .concat();
    expect(
        &bytes,
        Centiseconds(0),
        [G, CLEAR, CLEAR, CLEAR, CLEAR, CLEAR],
    );
    expect(&bytes, Centiseconds(1), [G, CLEAR, CLEAR, CLEAR, W, R]);
    expect(&bytes, Centiseconds(65536), [R, G, B, R, G, B]);
    expect(&bytes, Centiseconds(65537), [G, G, B, R, G, B]);
}

#[test]
fn first_frame_and_work_stay_independent_of_the_tail() {
    let mut store = Images::default();
    let bytes = [HEADER, GREEN, STRIPES, b";"].concat();
    let selected = gif_frame(&bytes, Index(0)).unwrap().unwrap();
    for end in [bytes.len(), HEADER.len() + GREEN.len() + 1] {
        let id = store
            .decode_if(&bytes[..end], |pixels, expansion| {
                assert_eq!((pixels, expansion), (6, Expansion::GifIndices(1)));
                true
            })
            .unwrap();
        assert_eq!(store.get(id).unwrap().rgba, selected.rgba);
    }
    let pattern = include_bytes!("../../../../../tests/fixtures/pattern.gif");
    let id = store.decode(pattern).unwrap();
    assert_eq!(
        store.get(id).unwrap().rgba,
        gif_frame(pattern, Index(0)).unwrap().unwrap().rgba
    );
}

#[test]
fn application_data_preserves_control_and_alternate_loop_counts_use_both_bytes() {
    let bytes = [
        HEADER,
        b"!\xff\x0bANIMEXTS1.0\x03\x01\0\x01\0",
        &control(5, 2),
        b"!\xff\x0bOTHERAPP123\x03!,;\0",
        GREEN,
        LOCAL,
        b";",
    ]
    .concat();
    expect(&bytes, Centiseconds(3 * 256 + 1), [CLEAR; 6]);
    expect(
        &bytes,
        Centiseconds(3 * 257),
        [CLEAR, CLEAR, CLEAR, CLEAR, W, R],
    );
}

#[test]
fn consecutive_previous_disposals_reveal_the_last_retained_screen() {
    let bytes = [
        HEADER,
        &control(12, 1),
        STRIPES,
        GREEN,
        &control(12, 1),
        STRIPES,
        &control(12, 1),
        LOCAL,
        GREEN,
        b";",
    ]
    .concat();
    expect(&bytes, Index(1), [G, CLEAR, CLEAR, CLEAR, CLEAR, CLEAR]);
    expect(&bytes, Index(3), [G, CLEAR, CLEAR, CLEAR, W, R]);
    expect(&bytes, Index(4), [G, CLEAR, CLEAR, CLEAR, CLEAR, CLEAR]);
}
