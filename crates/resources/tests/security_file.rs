use resources::{HttpError, ResponseDecoder};

fn read(reply: &[u8], slice: usize) -> Result<Vec<u8>, HttpError> {
    let mut decoder = ResponseDecoder::security_file();
    for part in reply.chunks(slice) {
        decoder.push(part)?;
    }
    decoder.finish().map(|r| r.body)
}

#[test]
fn publisher_files_require_one_complete_identity_body() {
    for reply in [
        &b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabc"[..],
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n1\r\na\r\n2\r\nbc\r\n0\r\n\r\n",
    ] {
        for size in 1..=reply.len() {
            assert_eq!(read(reply, size).unwrap(), b"abc");
        }
        assert!(read(&reply[..reply.len() - 1], 1).is_err());
        assert!(read(&[reply, b"x"].concat(), 1).is_err());
    }
}

#[test]
fn no_redirect_empty_body_content_coding_or_ambiguous_size() {
    for response in [
        "302 Found\r\nLocation: https://other.test/\r\nContent-Length: 1\r\n\r\nx",
        "200 OK\r\nContent-Encoding: gzip\r\nContent-Length: 2\r\n\r\nxx",
        "200 OK\r\nContent-Encoding: identity\r\nContent-Encoding: identity\r\nContent-Length: 1\r\n\r\nx",
        "200 OK\r\nContent-Length: 0\r\n\r\n",
        "200 OK\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
        "200 OK\r\nContent-Length: 1\r\nTransfer-Encoding: chunked\r\n\r\nx",
    ] {
        let bytes = format!("HTTP/1.1 {response}");
        assert!(read(bytes.as_bytes(), 1).is_err());
    }
}

#[test]
fn bound_declared_bytes_before_reading_payload() {
    let full = 4 << 20;
    let header = format!("HTTP/1.1 200 OK\r\nContent-Length: {full}\r\n\r\n");
    let mut reply = header.into_bytes();
    reply.resize(reply.len() + full, 1);
    assert_eq!(read(&reply, 8192).unwrap().len(), full);
    for raw in [
        "Content-Length: 4194305\r\n\r\n",
        "Transfer-Encoding: chunked\r\n\r\n400001\r\n",
        "Transfer-Encoding: chunked\r\n\r\n1\r\na\r\n400000\r\n",
    ] {
        let response = format!("HTTP/1.1 200 OK\r\n{raw}");
        assert_eq!(read(response.as_bytes(), 1), Err(HttpError::BodyLimit));
    }
}
