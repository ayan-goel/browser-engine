use resources::{DocumentBudget, HttpError, ResponseDecoder};

const GZIP: &[u8] = &[
    31, 139, 8, 0, 0, 0, 0, 0, 2, 3, 75, 76, 74, 78, 196, 64, 0, 113, 187, 218, 43, 21, 0, 0, 0,
];
const ZLIB: &[u8] = &[120, 156, 75, 76, 74, 78, 196, 64, 0, 88, 117, 8, 11];

fn wire(coding: &str, bytes: &[u8], chunked: bool) -> Vec<u8> {
    let mut wire = format!("HTTP/1.1 200 OK\r\nContent-Encoding: {coding}\r\n").into_bytes();
    if chunked {
        wire.extend(b"Transfer-Encoding: chunked\r\n\r\n");
        for &byte in bytes {
            wire.extend(b"1\r\n");
            wire.push(byte);
            wire.extend(b"\r\n");
        }
        wire.extend(b"0\r\n\r\n");
    } else {
        wire.extend(format!("Content-Length: {}\r\n\r\n", bytes.len()).as_bytes());
        wire.extend(bytes);
    }
    wire
}

#[test]
fn framing_counts_encoded_bytes_and_returns_decoded_content() {
    for (coding, stream) in [("GZip", GZIP), ("DeFlAtE", ZLIB)] {
        for chunked in [false, true] {
            let bytes = wire(coding, stream, chunked);
            for cut in 0..=bytes.len() {
                let mut decoder = ResponseDecoder::new();
                let mut budget = DocumentBudget::default();
                assert_eq!(
                    decoder.push_for_document(&bytes[..cut], &mut budget),
                    Ok(cut == bytes.len())
                );
                assert!(
                    decoder
                        .push_for_document(&bytes[cut..], &mut budget)
                        .unwrap()
                );
                let response = decoder.finish().unwrap();
                assert_eq!(response.body, b"abc".repeat(7));
                assert_eq!(
                    response.headers[0],
                    ("content-encoding".into(), coding.into())
                );
                if !chunked {
                    assert_eq!(
                        response.headers[1],
                        ("content-length".into(), stream.len().to_string())
                    );
                }
                assert_eq!(budget.used(), 21);
            }
        }
    }
}

#[test]
fn coding_errors_are_terminal_even_after_output() {
    for (coding, stream) in [("gzip", GZIP), ("deflate", ZLIB)] {
        let mut corrupt = stream.to_vec();
        *corrupt.last_mut().unwrap() ^= 1;
        for chunked in [false, true] {
            for bytes in [
                corrupt.clone(),
                stream[..stream.len() - 1].to_vec(),
                [stream, b"!"].concat(),
            ] {
                let mut decoder = ResponseDecoder::new();
                let mut budget = DocumentBudget::default();
                assert_eq!(
                    decoder.push_for_document(&wire(coding, &bytes, chunked), &mut budget),
                    Err(HttpError::InvalidEncoding)
                );
                assert_eq!(budget.used(), 21);
                assert_eq!(decoder.push(&[]), Err(HttpError::InvalidEncoding));
                assert_eq!(decoder.finish().unwrap_err(), HttpError::InvalidEncoding);
            }
        }
    }
}

#[test]
fn no_coding_guessing_or_stacking() {
    for coding in [
        "br",
        "compress",
        "zstd",
        "",
        "gzip, deflate",
        "gzip\r\nContent-Encoding: gzip",
        "gzip\r\nContent-Encoding: identity",
        "identity\r\nContent-Encoding: deflate",
    ] {
        assert_eq!(
            ResponseDecoder::new().push(&wire(coding, GZIP, false)),
            Err(HttpError::UnsupportedEncoding)
        );
    }
    for (coding, stream) in [
        ("deflate", &ZLIB[2..9]),
        ("deflate", GZIP),
        ("gzip", ZLIB),
        ("gzip", &[]),
    ] {
        assert_eq!(
            ResponseDecoder::new().push(&wire(coding, stream, false)),
            Err(HttpError::InvalidEncoding)
        );
    }
}

#[test]
fn no_payload_on_bodyless_status_even_with_representation_metadata() {
    let mut response = ResponseDecoder::new();
    assert!(
        response
            .push(b"HTTP/1.1 304 Cached\r\nContent-Length: 25\r\nContent-Encoding: gzip\r\n\r\n")
            .unwrap()
    );
    assert!(response.finish().unwrap().body.is_empty());
}

#[test]
fn cancellation_truncation_and_surplus_prevent_release() {
    let bytes = wire("gzip", GZIP, false);
    for cut in 0..=bytes.len() {
        let mut decoder = ResponseDecoder::new();
        decoder.push(&bytes[..cut]).unwrap();
        decoder.cancel();
        assert_eq!(decoder.push(&bytes[cut..]), Err(HttpError::Cancelled));
        assert_eq!(decoder.finish().unwrap_err(), HttpError::Cancelled);
    }
    let mut decoder = ResponseDecoder::new();
    decoder.push(&bytes[..bytes.len() - 1]).unwrap();
    assert_eq!(decoder.finish().unwrap_err(), HttpError::Truncated);
    let mut decoder = ResponseDecoder::new();
    decoder.push(&bytes).unwrap();
    assert_eq!(decoder.push(b"!"), Err(HttpError::Surplus));
    assert_eq!(decoder.finish().unwrap_err(), HttpError::Surplus);
}
