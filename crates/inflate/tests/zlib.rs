use inflate::{Decoder, Invalid};

// Fixed codes with overlapping matches exercise cancellation within a match.
const ABC: &[u8] = &[120, 156, 75, 76, 74, 78, 196, 64, 0, 88, 117, 8, 11];

#[test]
fn every_prefix_requires_the_remaining_input() {
    for cut in 0..ABC.len() {
        let mut decoder = Decoder::zlib();
        decoder.push(&ABC[..cut], |_| Ok::<_, Invalid>(())).unwrap();
        assert_eq!(decoder.finish(), Err(Invalid));
    }
    let mut output = Vec::new();
    let mut decoder = Decoder::zlib();
    for byte in ABC.chunks(1) {
        decoder
            .push(byte, |b| {
                output.push(b);
                Ok::<_, Invalid>(())
            })
            .unwrap();
    }
    decoder.finish().unwrap();
    assert_eq!(output, b"abc".repeat(7));
}

#[test]
fn sink_error_stops_a_match_and_retires_the_stream() {
    let mut decoder = Decoder::zlib();
    let mut count = 0;
    assert_eq!(
        decoder.push(ABC, |_| {
            count += 1;
            if count == 6 { Err(Invalid) } else { Ok(()) }
        }),
        Err(Invalid)
    );
    assert_eq!(count, 6);
    assert_eq!(decoder.push(&[], |_| Ok(())), Err(Invalid));
    assert_eq!(decoder.finish(), Err(Invalid));
}

#[test]
fn bytes_after_adler_are_never_a_second_stream() {
    let mut decoder = Decoder::zlib();
    decoder.push(ABC, |_| Ok::<_, Invalid>(())).unwrap();
    assert_eq!(
        decoder.push(ABC, |_| panic!("unexpected output")),
        Err(Invalid)
    );
    assert_eq!(decoder.finish(), Err(Invalid));
}
