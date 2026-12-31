use super::{Malformed, decode};

#[test]
fn fixed_overlapping_matches_stop_at_the_exact_output_limit() {
    // The complete stream produces 21 bytes using a distance of three.
    let bytes = [120, 156, 75, 76, 74, 78, 196, 64, 0, 88, 117, 8, 11];
    for expected in [20, 21, 22] {
        let mut result: Vec<u8> = Vec::new();
        let status = decode(&bytes, expected, |bytes| {
            result.extend(bytes);
            Ok(())
        });
        assert_eq!(status.is_ok(), expected == 21);
        // A span past the limit is refused as a whole.
        let kept: &[u8] = if expected < 21 {
            b""
        } else {
            b"abcabcabcabcabcabcabc"
        };
        assert_eq!(result, kept);
    }
}

#[test]
fn rejects_invalid_headers_blocks_and_checksums() {
    for stream in [
        &[120, 155, 3, 0, 0, 0, 0, 1][..],
        &[120, 156, 7, 0, 0, 0, 1],
        &[120, 156, 1, 0, 0, 0, 0, 0, 0, 0, 1],
        &[120, 156, 3, 0, 0, 0, 0, 2],
        &[120, 156, 3, 0, 0, 0, 0, 0, 1],
    ] {
        assert_eq!(decode(stream, 0, |_| Ok(())), Err(Malformed));
    }
}

#[test]
fn dynamic_stream_wraps_history_and_propagates_early_stop() {
    // This fixed zlib vector expands to ten thousand repetitions of ABCD.
    let mut stream = vec![
        120, 156, 237, 195, 1, 9, 0, 0, 8, 3, 176, 108, 215, 247, 207, 36, 152, 99, 131, 101, 182,
        81,
    ];
    stream.resize(60, 85);
    stream.extend([255, 1, 144, 203, 152, 249]);
    let mut output: Vec<u8> = Vec::new();
    decode(&stream, 40_000, |bytes| {
        output.extend(bytes);
        Ok(())
    })
    .unwrap();
    assert_eq!(output, b"ABCD".repeat(10_000));
    let mut calls = 0;
    let status = decode(&stream, 40_000, |_| {
        calls += 1;
        Err(Malformed)
    });
    assert_eq!(status, Err(Malformed));
    assert_eq!(calls, 1);
}

#[test]
fn history_crosses_block_boundaries_but_never_precedes_the_stream() {
    // Stored "abc" followed by a fixed-code match of length and distance 3.
    let stream = [
        120, 1, 0, 3, 0, 252, 255, 97, 98, 99, 3, 34, 0, 8, 12, 2, 77,
    ];
    let mut output: Vec<u8> = Vec::new();
    decode(&stream, 6, |bytes| {
        output.extend(bytes);
        Ok(())
    })
    .unwrap();
    assert_eq!(output, b"abcabc");

    let no_prefix = [120, 1, 3, 34, 0, 8, 12, 2, 77];
    assert_eq!(
        decode(&no_prefix, 6, |_| panic!("invalid match emitted a byte")),
        Err(Malformed)
    );
}

#[test]
fn truncated_dynamic_header_and_invalid_counts_are_rejected() {
    for payload in [&[0xed, 0xc3][..], &[0xfd, 0x00, 0x00], &[5, 0, 0, 0, 0]] {
        let mut stream = vec![120, 156];
        stream.extend(payload);
        stream.extend([0, 0, 0, 1]);
        assert_eq!(decode(&stream, 0, |_| Ok(())), Err(Malformed));
    }
}
