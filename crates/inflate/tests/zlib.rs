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
    let mut output: Vec<u8> = Vec::new();
    let mut decoder = Decoder::zlib();
    for byte in ABC.chunks(1) {
        decoder
            .push(byte, |b| {
                output.extend(b);
                Ok::<_, Invalid>(())
            })
            .unwrap();
    }
    decoder.finish().unwrap();
    assert_eq!(output, b"abc".repeat(7));
}

#[test]
fn a_sink_error_retires_the_stream() {
    let mut decoder = Decoder::zlib();
    let mut seen: Vec<u8> = Vec::new();
    // Cut inside the match, so the sink accepts one span and not the next.
    decoder
        .push(&ABC[..6], |bytes| {
            seen.extend(bytes);
            Ok::<_, Invalid>(())
        })
        .unwrap();
    assert!(b"abcabc".starts_with(&seen) && !seen.is_empty());
    assert_eq!(decoder.push(&ABC[6..], |_| Err(Invalid)), Err(Invalid));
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

/// A stream of the given blocks with a correct checksum.
fn zlib(blocks: &[u8], output: &[u8]) -> Vec<u8> {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in output {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    [&[120, 1], blocks, &(b << 16 | a).to_be_bytes()].concat()
}

#[test]
fn long_streams_decode_alike_however_they_are_cut() {
    // Stored blocks with matches of every distance across their seams. The
    // window slides several times and its contents must stay reachable.
    let mut bits = Writer::default();
    let mut output = Vec::new();
    let mut seed = 7u32;
    for part in 0..6 {
        let data: Vec<u8> = (0..30_000)
            .map(|_| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (seed >> 16) as u8
            })
            .collect();
        // A stored block starts on a byte after its three header bits.
        bits.put(0, 3);
        bits.used = bits.bytes.len() * 8;
        for word in [data.len() as u16, !(data.len() as u16)] {
            bits.bytes.extend(word.to_le_bytes());
        }
        bits.bytes.extend(&data);
        bits.used = bits.bytes.len() * 8;
        output.extend(&data);
        // A fixed block with one match of length 258 at the farthest
        // distance that 13 extra bits express, 32768.
        let last = part == 5;
        bits.put(u32::from(last), 1);
        bits.put(1, 2);
        if output.len() >= 32_768 {
            bits.code(0b1100_0101, 8);
            bits.code(29, 5);
            bits.put(8191, 13);
            for _ in 0..258 {
                output.push(output[output.len() - 32_768]);
            }
        }
        bits.code(0, 7);
    }
    let stream = zlib(&bits.bytes, &output);
    for size in [1, 2, 7, 8, 9, 63, 4096, stream.len()] {
        let mut decoder = Decoder::zlib();
        let mut seen: Vec<u8> = Vec::new();
        for part in stream.chunks(size) {
            decoder
                .push(part, |bytes| {
                    seen.extend(bytes);
                    Ok::<_, Invalid>(())
                })
                .unwrap();
        }
        assert_eq!(decoder.finish(), Ok(()));
        assert!(seen == output, "{size}");
    }
}

#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    used: usize,
}

impl Writer {
    fn put(&mut self, value: u32, count: usize) {
        for bit in 0..count {
            if self.used.is_multiple_of(8) {
                self.bytes.push(0);
            }
            let last = self.bytes.len() - 1;
            self.bytes[last] |= ((value >> bit & 1) as u8) << (self.used % 8);
            self.used += 1;
        }
    }

    /// Prefix codes travel with their most significant bit first.
    fn code(&mut self, value: u32, count: usize) {
        self.put(value.reverse_bits() >> (32 - count), count);
    }
}

#[test]
fn a_match_cannot_reach_beyond_the_advertised_window() {
    // A 256-byte window, then a match at distance 257.
    let mut blocks = vec![0, 44, 1, !44, !1];
    let output: Vec<u8> = (0..300u32).map(|n| (n * 7) as u8).collect();
    blocks.extend(&output);
    for valid in [true, false] {
        // Codes 14 and 15 start at 129 and 193, code 16 at 257.
        let (code, bits_of) = if valid { (15, 6) } else { (16, 7) };
        let mut bits = Writer::default();
        bits.put(1, 1);
        bits.put(1, 2);
        bits.code(1, 7);
        bits.code(code, 5);
        bits.put(if valid { 63 } else { 0 }, bits_of);
        bits.code(0, 7);
        let mut expected = output.clone();
        if valid {
            for _ in 0..3 {
                expected.push(expected[expected.len() - 256]);
            }
        }
        let mut stream = zlib(&[&blocks[..], &bits.bytes].concat(), &expected);
        // CMF 0x08 advertises 256 bytes. Its check bits must agree.
        (stream[0], stream[1]) = (0x08, 0x1d);
        let mut decoder = Decoder::zlib();
        let result = decoder.push(&stream, |_| Ok::<_, Invalid>(()));
        assert_eq!(result.is_ok(), valid);
    }
}

#[test]
fn a_window_that_fills_after_the_last_input_byte_still_empties() {
    // One fixed block: a zero, then matches of 258 bytes at distance one.
    // Codes go out most significant bit first and fields the other way.
    for matches in 100..420 {
        let (mut bytes, mut used) = (vec![], 0);
        let mut bit = |value: u32| {
            if used % 8 == 0 {
                bytes.push(0);
            }
            *bytes.last_mut().unwrap() |= (value as u8 & 1) << (used % 8);
            used += 1;
        };
        for value in [1, 1, 0] {
            bit(value);
        }
        let codes = std::iter::once((0b0011_0000, 8))
            .chain((0..matches).flat_map(|_| [(0b1100_0101, 8), (0, 5)]))
            .chain([(0, 7)]);
        for (code, length) in codes {
            (0..length).rev().for_each(|i| bit(code >> i));
        }
        let output = vec![0; 1 + 258 * matches];
        let stream = zlib(&bytes, &output);
        for cut in [1, 7, stream.len()] {
            let (mut decoder, mut seen) = (Decoder::zlib(), vec![]);
            for part in stream.chunks(cut) {
                let take = |bytes: &[u8]| {
                    seen.extend_from_slice(bytes);
                    Ok::<_, Invalid>(())
                };
                decoder.push(part, take).unwrap();
            }
            decoder.finish().unwrap();
            assert!(seen == output, "{matches} {cut}");
        }
    }
}
