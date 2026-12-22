use resources::{HttpError, ResponseDecoder};

const BODY: usize = 8 * 1024 * 1024;
const METADATA: usize = 64 * 1024;
const CHUNKED: &[u8] = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";

#[test]
fn fixed_and_chunked_enforce_the_same_body_ceiling() {
    for size in [BODY - 1, BODY] {
        let payload = vec![0xff; size];
        let mut fixed = ResponseDecoder::new();
        let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\n\r\n");
        assert_eq!(fixed.push(head.as_bytes()), Ok(false));
        assert_eq!(fixed.push(&payload), Ok(true));
        assert_eq!(fixed.finish().unwrap().body, payload);

        let mut chunked = ResponseDecoder::new();
        chunked.push(CHUNKED).unwrap();
        chunked.push(b"1\r\n\xff\r\n").unwrap();
        chunked
            .push(format!("{:X}\r\n", size - 1).as_bytes())
            .unwrap();
        assert_eq!(chunked.push(&payload[1..]), Ok(false));
        assert_eq!(chunked.push(b"\r\n0\r\n\r\n"), Ok(true));
        assert_eq!(chunked.finish().unwrap().body, payload);
    }
}

#[test]
fn fail_oversize_declarations_before_payload() {
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", BODY + 1);
    assert_eq!(
        ResponseDecoder::new().push(head.as_bytes()),
        Err(HttpError::BodyLimit)
    );
    let mut decoder = ResponseDecoder::new();
    decoder.push(CHUNKED).unwrap();
    decoder.push(b"1\r\na\r\n").unwrap();
    assert_eq!(
        decoder.push(format!("{BODY:x}\r\n").as_bytes()),
        Err(HttpError::BodyLimit)
    );
    assert_eq!(decoder.finish().unwrap_err(), HttpError::BodyLimit);
}

#[test]
fn charge_status_headers_and_chunk_overhead_together() {
    for size in [METADATA - 1, METADATA, METADATA + 1] {
        let prefix = "HTTP/1.1 204 OK\r\nX: ";
        let suffix = "\r\n\r\n";
        let value = "a".repeat(size - prefix.len() - suffix.len());
        let wire = format!("{prefix}{value}{suffix}");
        let expected = if size > METADATA {
            Err(HttpError::MetadataLimit)
        } else {
            Ok(true)
        };
        assert_eq!(ResponseDecoder::new().push(wire.as_bytes()), expected);

        let mut decoder = ResponseDecoder::new();
        decoder.push(CHUNKED).unwrap();
        let overhead = CHUNKED.len() + b"1;x=\r\n\r\n0\r\n\r\n".len();
        decoder
            .push(format!("1;x={}\r\ny\r\n0\r\n", "a".repeat(size - overhead)).as_bytes())
            .unwrap();
        assert_eq!(decoder.push(b"\r\n"), expected);
    }
    assert_eq!(
        ResponseDecoder::new().push(&vec![b'A'; METADATA + 1]),
        Err(HttpError::MetadataLimit)
    );
}

#[test]
fn tiny_fields_cannot_amplify_header_storage() {
    for count in [99, 100, 101] {
        let wire = format!("HTTP/1.1 204 OK\r\n{}\r\n", "X:\r\n".repeat(count));
        let expected = if count > 100 {
            Err(HttpError::FieldLimit)
        } else {
            Ok(true)
        };
        assert_eq!(ResponseDecoder::new().push(wire.as_bytes()), expected);
    }
}
