use super::*;

#[test]
fn no_truncated_or_corrupt_tail_publishes_even_an_earlier_selection() {
    let bytes = [HEADER, LOOP, GREEN, &control(5, 1), LOCAL, b";"].concat();
    for end in 0..bytes.len() {
        assert_eq!(
            gif_frame(&bytes[..end], Index(0)).err(),
            Some(Malformed),
            "{end}"
        );
    }
    for (pos, value) in [
        (1, 2),
        (3, 2),
        (5, 0),
        (9, 0x98),
        (16, 1),
        (18, 0x14),
        (20, 1),
        (21, 1),
    ] {
        let mut bad = LOCAL.to_vec();
        bad[pos] = value;
        let file = [HEADER, GREEN, &bad, b";"].concat();
        assert_eq!(gif_frame(&file, Index(0)).err(), Some(Malformed), "{pos}");
    }
}

#[test]
fn rejects_ambiguous_controls_loops_and_trailers() {
    let gce = control(0, 1);
    for bytes in [
        [HEADER, b";"].concat(),
        [HEADER, GREEN, b";;"].concat(),
        [HEADER, GREEN, &gce, b";"].concat(),
        [HEADER, &gce, &gce, GREEN, b";"].concat(),
        [HEADER, &control(16, 1), GREEN, b";"].concat(),
        [HEADER, LOOP, LOOP, GREEN, b";"].concat(),
        [HEADER, GREEN, LOOP, STRIPES, b";"].concat(),
        [HEADER, b"!\xff\x0bNETSCAPE2.0\x02\x01\0\0", GREEN, b";"].concat(),
    ] {
        assert_eq!(gif_frame(&bytes, Index(0)).err(), Some(Malformed));
    }
    for extension in [&control(2, 1)[..], b"!\x01\x0c"] {
        let bytes = [HEADER, extension, GREEN, b";"].concat();
        assert_eq!(gif_frame(&bytes, Index(0)).err(), Some(Unsupported));
    }
}

#[test]
fn discarded_streams_still_require_valid_palettes_and_exact_output() {
    let mut transparent = control(5, 1);
    transparent[6] = 2;
    let mut header = HEADER.to_vec();
    header[11] = 4;
    let mut too_short = GREEN.to_vec();
    too_short[5] = 2;
    let mut surplus = LOCAL.to_vec();
    surplus[5] = 1;
    for bytes in [
        [&header[..], GREEN, b";"].concat(),
        [HEADER, GREEN, &transparent, LOCAL, b";"].concat(),
        [HEADER, &control(12, 1), &too_short, GREEN, b";"].concat(),
        [HEADER, &control(8, 1), &surplus, GREEN, b";"].concat(),
    ] {
        assert_eq!(gif_frame(&bytes, Index(1)).err(), Some(Malformed));
        assert_eq!(gif_frame(&bytes, Index(usize::MAX)).err(), Some(Malformed));
    }
}
