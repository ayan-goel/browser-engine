use resources::{HttpError, Response, ResponseDecoder};

fn decode(parts: &[&[u8]]) -> Result<Response, HttpError> {
    let mut decoder = ResponseDecoder::new();
    for part in parts {
        decoder.push(part)?;
    }
    decoder.finish()
}

fn fragmented(wire: &[u8], status: u16, body: &[u8]) {
    // Every split includes CR/LF boundaries and both zero-length edge calls.
    for cut in 0..=wire.len() {
        let response = decode(&[&wire[..cut], &wire[cut..]]).unwrap();
        assert_eq!(response.status, status);
        assert_eq!(response.body, body);
        if cut < wire.len() {
            assert_eq!(decode(&[&wire[..cut]]).unwrap_err(), HttpError::Truncated);
        }
    }
    let mut decoder = ResponseDecoder::new();
    for (index, byte) in wire.iter().enumerate() {
        assert_eq!(decoder.push(&[*byte]), Ok(index + 1 == wire.len()));
    }
    assert_eq!(decoder.finish().unwrap().body, body);
}

#[test]
fn binary_body_and_http_error_survive_fragmentation() {
    let wire = b"HTTP/1.1 404 Not Found\r\nCoNTent-length:\t5 \r\nX-Note: a:b \r\nX-Note: c\r\n\r\na\x00\r\n\xff";
    fragmented(wire, 404, b"a\x00\r\n\xff");
    let response = decode(&[wire]).unwrap();
    assert_eq!(
        response.headers,
        [
            ("content-length".into(), "5".into()),
            ("x-note".into(), "a:b".into()),
            ("x-note".into(), "c".into())
        ]
    );
}

#[test]
fn chunked_binary_and_quoted_extensions_survive_fragmentation() {
    let wire = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: ChUnKeD\r\n\r\n03;bar=7; flag\r\n\r\nX\r\na ;x = \"a;\\\"b\"\r\n0123456789\r\n00;end\r\n\r\n";
    fragmented(wire, 200, b"\r\nX0123456789");
}

#[test]
fn empty_and_bodyless_responses() {
    fragmented(b"HTTP/1.1 204 No Content\r\n\r\n", 204, b"");
    fragmented(
        b"HTTP/1.1 304 Not Modified\r\nContent-Length: 36\r\n\r\n",
        304,
        b"",
    );
    fragmented(b"HTTP/1.1 200 \r\nContent-Length: 0\r\n\r\n", 200, b"");
    fragmented(
        b"HTTP/1.1 302 Found\r\nLocation: /next\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
        302,
        b"",
    );
}

#[test]
fn refuse_malformed_heads_under_whole_and_byte_feeds() {
    for head in [
        "HTTP/1.0 200 OK\r\nContent-Length: 0",
        "HTTP/1.1 101 Switch",
        "HTTP/1.1 600 Test",
        "HTTP/1.1 20 OK",
        "HTTP/1.1 200",
        "HTTP/1.1 +20 OK",
        "HTTP/1.1 200 O\0K",
        "HTTP/1.1 204 No Content\r\nContent-Length: 0",
        "HTTP/1.1 205 Reset\r\nContent-Length: 1",
        "HTTP/1.1 200 OK\nContent-Length: 0",
        "HTTP/1.1 200 OK\rX: value\r\nContent-Length: 0",
    ] {
        let wire = format!("{head}\r\n\r\n");
        let whole = ResponseDecoder::new()
            .push(wire.as_bytes())
            .expect_err(head);
        let bytes = wire.as_bytes().chunks(1).collect::<Vec<_>>();
        assert_eq!(decode(&bytes).unwrap_err(), whole, "{head:?}");
    }
    for field in [
        ": value",
        "X Bad: value",
        "X-Bad : value",
        "X: \0",
        "X: a\nb",
        " X: y",
        "\tcontinued",
        "MissingColon",
        "Bad@: 1",
        "X: \u{7f}",
        "X: é",
        "Content-Length: 0",
        "content-length: 1",
        "Transfer-Encoding: chunked",
        "Content-Encoding: gzip",
        "Content-Encoding: br",
        "Trailer: X-Test",
    ] {
        let wire = format!("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n{field}\r\n\r\n");
        let whole = decode(&[wire.as_bytes()]).expect_err(field);
        let bytes = wire.as_bytes().chunks(1).collect::<Vec<_>>();
        assert_eq!(decode(&bytes).unwrap_err(), whole, "{field:?}");
    }
}

#[test]
fn explicit_unambiguous_framing_only() {
    for field in [
        "X: 1",
        "Content-Length: +1",
        "Content-Length: -1",
        "Content-Length:",
        "Content-Length: 1, 1",
        "Content-Length: 18446744073709551616",
        "Transfer-Encoding: gzip, chunked",
        "Transfer-Encoding: identity",
        "Transfer-Encoding: chunked\r\nTransfer-Encoding: chunked",
        "Transfer-Encoding: chunked\r\nContent-Length: 1",
    ] {
        let wire = format!("HTTP/1.1 200 OK\r\n{field}\r\n\r\n");
        assert!(
            ResponseDecoder::new().push(wire.as_bytes()).is_err(),
            "{field}"
        );
    }
}

#[test]
fn malformed_chunks_and_trailers_are_terminal() {
    let head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";
    for body in [
        "",
        "-1",
        "+1",
        " 1",
        "0x10",
        "1 ",
        "1;",
        "1;=x",
        "1;x=",
        "1;x=\"bad",
        "1;x=\"a\"b",
        "1;x=\0",
        "ffffffffffffffffffffffff",
        "1\r\nxX",
        "1\r\nx\rX",
        "0\r\nContent-Length: 1",
        "0\r\nX: value",
    ] {
        let mut decoder = ResponseDecoder::new();
        decoder.push(head).unwrap();
        let error = decoder
            .push(format!("{body}\r\n\r\n").as_bytes())
            .expect_err(body);
        assert_eq!(decoder.push(b"0\r\n\r\n"), Err(error));
        assert_eq!(decoder.finish().unwrap_err(), error);
    }
}

#[test]
fn no_second_response_or_partial_result_after_cancel() {
    let wire = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi";
    assert_eq!(decode(&[wire, wire]).unwrap_err(), HttpError::Surplus);
    assert_eq!(
        decode(&[&[wire.as_slice(), wire].concat()]).unwrap_err(),
        HttpError::Surplus
    );
    let chunked = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nhi\r\n0\r\n\r\n";
    for wire in [wire.as_slice(), chunked.as_slice()] {
        for cut in 0..=wire.len() {
            let mut decoder = ResponseDecoder::new();
            decoder.push(&wire[..cut]).unwrap();
            decoder.cancel();
            assert_eq!(decoder.push(&wire[cut..]), Err(HttpError::Cancelled));
            assert_eq!(decoder.finish().unwrap_err(), HttpError::Cancelled);
        }
    }
}
