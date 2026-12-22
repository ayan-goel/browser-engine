use resources::{
    Get, HttpError, MediaType, RequestError, ResponseDecoder, StaticError, StaticResponse,
    Subresource, Url,
};

fn document() -> Get {
    Get::document(Url::parse("https://example.org/docs/").unwrap()).unwrap()
}

fn classify(request: &Get, status: u16, fields: &str) -> Result<StaticResponse, StaticError> {
    let wire = format!("HTTP/1.1 {status} Test\r\nContent-Length: 1\r\n{fields}\r\n\r\nx");
    let mut decoder = ResponseDecoder::new();
    decoder.push(wire.as_bytes()).unwrap();
    decoder.finish_static(request)
}

#[test]
fn media_must_match_the_original_destination() {
    let doc = document();
    let style = doc.subresource(Subresource::Style, "a.css").unwrap();
    let image = doc.subresource(Subresource::Image, "b.png").unwrap();
    for (mime, allowed, expected) in [
        ("TEXT/Html; CHARSET=\"utf-8\"", &doc, MediaType::Html),
        (
            "text/html \t; charset \t= \t\"UTF-8\"",
            &doc,
            MediaType::Html,
        ),
        ("text/css; charset = UTF-8", &style, MediaType::Css),
        ("text/css;charset=UTF-8", &style, MediaType::Css),
        ("image/png", &image, MediaType::Png),
        ("image/gif", &image, MediaType::Gif),
        ("image/jpeg", &image, MediaType::Jpeg),
    ] {
        for request in [&doc, &style, &image] {
            let fields = format!("Content-Type: {mime}\r\nX-Content-Type-Options: nosniff");
            let result = classify(request, 200, &fields);
            if request.kind() == allowed.kind() {
                let StaticResponse::Content { media, body } = result.unwrap() else {
                    panic!("unexpected redirect")
                };
                assert_eq!((media, body), (expected, vec![b'x']));
            } else {
                assert_eq!(result.unwrap_err(), StaticError::MediaType);
            }
        }
    }
}

#[test]
fn no_sniffing_or_ambiguous_content() {
    for fields in [
        "Content-Encoding: identity",
        "Content-Type:",
        "Content-Type: text/plain",
        "Content-Type: text/html, text/html",
        "Content-Type: text/html; char set = utf-8",
        "Content-Type: text/html; charset = \"utf-8 \"",
        "Content-Type: text/html; charset = utf-8, utf-16",
        "Content-Type: text/html; charset = utf-8; charset=utf-8",
        "Content-Type: text/html; charset=utf-16",
        "Content-Type: text/html; charset=utf-8;",
        "Content-Type: text/html; charset=utf-8; charset=utf-8",
        "Content-Type: text/html\r\nCONTENT-TYPE: text/html",
    ] {
        assert_eq!(
            classify(&document(), 200, fields).unwrap_err(),
            StaticError::MediaType
        );
    }
    let image = document().subresource(Subresource::Image, "/").unwrap();
    for mime in ["image/svg+xml", "image/png; charset=utf-8"] {
        let fields = format!("Content-Type: {mime}");
        assert_eq!(
            classify(&image, 200, &fields).unwrap_err(),
            StaticError::MediaType
        );
    }
}

#[test]
fn unknown_and_unsupported_policies_block_both_delivery_and_redirects() {
    for field in [
        "Content-Security-Policy: default-src 'none'",
        "Content-Disposition: attachment",
        "Cross-Origin-Resource-Policy: same-origin",
        "Set-Cookie: key=value",
        "Refresh: 0",
        "X-Content-Type-Options: unknown",
        "X-Content-Type-Options: nosniff\r\nX-Content-Type-Options: nosniff",
        "Future-Required-Policy: on",
        "Connection: upgrade",
        "Content-Encoding: identity\r\nContent-Encoding: identity",
    ] {
        for (status, base) in [(200, "Content-Type: text/html"), (302, "Location: /b")] {
            let fields = format!("{base}\r\n{field}");
            assert_eq!(
                classify(&document(), status, &fields).unwrap_err(),
                StaticError::Policy
            );
        }
    }
}

#[test]
fn redirects_retain_kind_and_require_one_exact_origin_target() {
    let style = document().subresource(Subresource::Style, "a.css").unwrap();
    for status in [301, 302, 303, 307, 308] {
        let StaticResponse::Redirect(next) = classify(&style, status, "Location: b.css").unwrap()
        else {
            panic!("expected redirect")
        };
        assert_eq!(next.url().as_str(), "https://example.org/docs/b.css");
        assert_eq!(next.kind(), style.kind());
    }
    for fields in [
        "Connection: close",
        "Location: ",
        "Location: /a\r\nLocation: /a",
    ] {
        assert_eq!(
            classify(&style, 301, fields).unwrap_err(),
            StaticError::Location
        );
    }
    assert_eq!(
        classify(&style, 301, "Location: //example.org:444").unwrap_err(),
        StaticError::Request(RequestError::OriginChange)
    );
    assert_eq!(
        classify(&style, 200, "Location: /a\r\nContent-Type: text/css").unwrap_err(),
        StaticError::Location
    );
}

#[test]
fn status_is_distinct_from_incomplete_input() {
    for status in [201, 206, 300, 304, 305, 401, 404, 503] {
        let mut decoder = ResponseDecoder::new();
        let wire = format!("HTTP/1.1 {status} Test\r\nContent-Length: 0\r\n\r\n");
        decoder.push(wire.as_bytes()).unwrap();
        assert_eq!(
            decoder.finish_static(&document()).unwrap_err(),
            StaticError::Status(status)
        );
    }
    assert_eq!(
        ResponseDecoder::new()
            .finish_static(&document())
            .unwrap_err(),
        StaticError::Framing(HttpError::Truncated)
    );
}
