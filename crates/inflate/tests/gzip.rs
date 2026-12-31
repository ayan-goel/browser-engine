use inflate::{Decoder, Invalid};

// Synthetic "abc" repeated seven times. The header checksum below is
// independently computed over all optional fields, including their delimiters.
const MEMBER: &[u8] = &[
    31, 139, 8, 0, 0, 0, 0, 0, 2, 3, 75, 76, 74, 78, 196, 64, 0, 113, 187, 218, 43, 21, 0, 0, 0,
];
const OPTIONAL: &[u8] = b"\x1f\x8b\x08\x1f\0\0\0\0\x02\x03\x04\0AB\0\0file\0comment\0\x74\xf3";

fn decode(bytes: &[u8]) -> Result<Vec<u8>, Invalid> {
    let mut decoder = Decoder::gzip();
    let mut output = Vec::new();
    for byte in bytes.chunks(1) {
        decoder.push(byte, |b| {
            output.extend(b);
            Ok::<_, Invalid>(())
        })?;
    }
    decoder.finish()?;
    Ok(output)
}

#[test]
fn optional_fields_and_trailer_survive_byte_feeds() {
    let full = [OPTIONAL, &MEMBER[10..]].concat();
    for bytes in [MEMBER, &full] {
        assert_eq!(decode(bytes).unwrap(), b"abc".repeat(7));
        for end in 0..bytes.len() {
            assert_eq!(decode(&bytes[..end]), Err(Invalid));
        }
    }
}

#[test]
fn empty_fields_do_not_consume_the_first_block() {
    let mut bytes = MEMBER.to_vec();
    bytes[3] = 0x1c;
    bytes.splice(10..10, [0; 4]);
    assert_eq!(decode(&bytes).unwrap(), b"abc".repeat(7));
}

#[test]
fn reject_bad_method_flags_header_crc_body_crc_and_size() {
    for index in [0, 1, 2, 3, 17, 18, 19, 20, 21, 22, 23, 24] {
        let mut bytes = MEMBER.to_vec();
        bytes[index] ^= 0x80;
        assert_eq!(decode(&bytes), Err(Invalid));
    }
    for index in [5, 14, 17, 21, 29, 30] {
        let mut bytes = [OPTIONAL, &MEMBER[10..]].concat();
        bytes[index] ^= 1;
        assert_eq!(decode(&bytes), Err(Invalid));
    }
}

#[test]
fn reject_concatenation_and_trailing_garbage() {
    for extra in [MEMBER, &[0][..]] {
        assert_eq!(decode(&[MEMBER, extra].concat()), Err(Invalid));
    }
}
