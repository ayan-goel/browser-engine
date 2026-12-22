use resources::{DocumentBudget, HttpError, ResponseDecoder};

const ENCODED: usize = 8 << 20;
const DECODED: usize = 16 << 20;
const DOCUMENT: usize = 64 << 20;

fn chunked(coding: &str) -> ResponseDecoder {
    let mut decoder = ResponseDecoder::new();
    let head = format!(
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Encoding: {coding}\r\n\r\n"
    );
    assert!(!decoder.push(head.as_bytes()).unwrap());
    decoder
}

#[test]
fn encoded_limit_includes_skipped_fields_and_the_trailer_across_chunks() {
    // Vary the discarded name in a valid empty gzip member. A decoder that
    // subtracts decoded output from the wire allowance would charge nothing.
    let header = b"\x1f\x8b\x08\x08\0\0\0\0\0\xff";
    let tail = b"\0\x03\0\0\0\0\0\0\0\0\0";
    for size in [ENCODED - 1, ENCODED, ENCODED + 1] {
        let mut decoder = chunked("gzip");
        let first = size - tail.len();
        decoder.push(format!("{first:x}\r\n").as_bytes()).unwrap();
        decoder.push(header).unwrap();
        decoder.push(&vec![b'x'; first - header.len()]).unwrap();
        let next = decoder.push(format!("\r\n{:x}\r\n", tail.len()).as_bytes());
        if size > ENCODED {
            assert_eq!(next, Err(HttpError::BodyLimit));
            assert_eq!(decoder.finish().unwrap_err(), HttpError::BodyLimit);
        } else {
            assert_eq!(next, Ok(false));
            decoder.push(tail).unwrap();
            assert!(decoder.push(b"\r\n0\r\n\r\n").unwrap());
            assert!(decoder.finish().unwrap().body.is_empty());
        }
    }
    let mut decoder = ResponseDecoder::new();
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Encoding: deflate\r\nContent-Length: {}\r\n\r\n",
        ENCODED + 1
    );
    assert_eq!(decoder.push(head.as_bytes()), Err(HttpError::BodyLimit));
}

fn zeros(size: usize) -> Vec<u8> {
    // Python zlib level 6, raw DEFLATE of 1 MiB minus one zero byte,
    // Z_SYNC_FLUSH. The aligned prefix can repeat without external history.
    let mut block = vec![236, 193, 49, 1, 0, 0, 0, 194, 160, 245, 79, 109, 8, 95, 160];
    block.extend([0; 1016]);
    block.extend([46, 3, 0, 0, 255, 255]);
    let mut bytes = vec![120, 156];
    bytes.extend(block.repeat(16));
    // Vary the final stored block to straddle the real decoded ceiling.
    let tail = u16::try_from(size - (DECODED - 16)).unwrap();
    bytes.push(1);
    bytes.extend(tail.to_le_bytes());
    bytes.extend((!tail).to_le_bytes());
    bytes.resize(bytes.len() + usize::from(tail), 0);
    let adler = ((size as u32 % 65521) << 16) | 1;
    bytes.extend(adler.to_be_bytes());
    bytes
}

#[test]
fn dynamic_matches_reach_the_decoded_limit_independently_of_chunk_sizes() {
    for size in [DECODED - 1, DECODED, DECODED + 1] {
        let mut budget = DocumentBudget::default();
        let mut decoder = chunked("deflate");
        let stream = zeros(size);
        decoder
            .push(format!("{:x}\r\n", stream.len()).as_bytes())
            .unwrap();
        let result = decoder.push_for_document(&stream, &mut budget);
        assert_eq!(budget.used(), size.min(DECODED));
        if size > DECODED {
            assert_eq!(result, Err(HttpError::DecodedLimit));
            assert_eq!(decoder.finish().unwrap_err(), HttpError::DecodedLimit);
        } else {
            assert_eq!(result, Ok(false));
            assert!(
                decoder
                    .push_for_document(b"\r\n0\r\n\r\n", &mut budget)
                    .unwrap()
            );
            let response = decoder.finish().unwrap();
            assert_eq!(response.body.len(), size);
            assert!(response.body.iter().all(|&b| b == 0));
        }
    }
}

#[test]
fn document_can_run_out_mid_match_without_refunding_the_prefix() {
    let mut budget = DocumentBudget::default();
    let bytes = vec![0; ENCODED];
    for i in 0..8 {
        let n = if i < 7 { ENCODED } else { ENCODED - 6 };
        let mut decoder = ResponseDecoder::new();
        let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {n}\r\n\r\n");
        decoder
            .push_for_document(head.as_bytes(), &mut budget)
            .unwrap();
        decoder.push_for_document(&bytes[..n], &mut budget).unwrap();
        decoder.cancel();
    }
    assert_eq!(budget.used(), DOCUMENT - 6);
    // The sixth byte falls inside a distance-three match.
    let stream = [120, 156, 75, 76, 74, 78, 196, 64, 0, 88, 117, 8, 11];
    let mut decoder = chunked("deflate");
    decoder.push_for_document(b"d\r\n", &mut budget).unwrap();
    assert_eq!(
        decoder.push_for_document(&stream, &mut budget),
        Err(HttpError::DocumentLimit)
    );
    assert_eq!(decoder.finish().unwrap_err(), HttpError::DocumentLimit);
    assert_eq!(budget.used(), DOCUMENT);
}
