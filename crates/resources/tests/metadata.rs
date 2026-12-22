use resources::{Get, MediaType, ResponseDecoder, StaticError, StaticResponse, Url};

const FIELDS: &[&str] = &[
    "Date: Mon, 21 Dec 2026 19:20:00 GMT",
    "Last-Modified: Tue, 29 Feb 2000 00:00:00 GMT",
    "Expires: Thu, 01 Jan 1970 00:00:00 GMT",
    "Age: 42",
    "ETag: W/\"build-24.7_v1\"",
    "Cache-Control: Public,\tMAX-AGE=600, immutable",
    "Vary: accept-ENCODING",
    "Server: Docs/1.4",
    "Referrer-Policy: strict-origin-when-cross-origin",
];

fn classify(status: u16, fields: &str) -> Result<StaticResponse, StaticError> {
    let request = Get::document(Url::parse("https://example.org/docs/").unwrap()).unwrap();
    let wire = format!(
        "HTTP/1.1 {status} Test\r\nContent-Length: 1\r\nContent-Type: text/html\r\n{fields}\r\n\r\nx"
    );
    let mut decoder = ResponseDecoder::new();
    for byte in wire.as_bytes().chunks(1) {
        decoder.push(byte).map_err(StaticError::Framing)?;
    }
    decoder.finish_static(&request)
}

fn accepted(fields: &str) {
    let StaticResponse::Content { media, body } = classify(200, fields).unwrap() else {
        panic!("unexpected redirect");
    };
    assert_eq!((media, body), (MediaType::Html, vec![b'x']));
}

fn rejected(fields: &str) {
    assert_eq!(
        classify(200, fields).unwrap_err(),
        StaticError::Policy,
        "{fields}"
    );
}

#[test]
fn static_metadata_is_single_use_and_cannot_authorize_a_redirect() {
    accepted(&FIELDS.join("\r\n"));
    for field in FIELDS {
        let (name, value) = field.split_once(':').unwrap();
        rejected(&format!("{field}\r\n{}:{value}", name.to_ascii_lowercase()));
        rejected(&format!("{name}:\t "));
        let fields = format!("Location: /next\r\n{field}");
        assert_eq!(classify(302, &fields).unwrap_err(), StaticError::Policy);
    }
}

#[test]
fn timestamps_require_a_real_utc_instant_and_matching_weekday() {
    accepted("Date: Mon, 01 Jan 0001 00:00:00 GMT");
    accepted("Date: Fri, 31 Dec 9999 23:59:59 GMT");
    accepted("Last-Modified: Fri, 01 Mar 2024 00:00:00 GMT");
    for date in [
        "Sun, 31 Dec 0000 23:59:59 GMT",
        "Thu, 29 Feb 1900 00:00:00 GMT",
        "Tue, 31 Apr 2024 00:00:00 GMT",
        "Tue, 00 Jan 2024 00:00:00 GMT",
        "Tue, 01 Jan 2024 00:00:00 GMT",
        "Mon, 01 Jan 2024 24:00:00 GMT",
        "Mon, 01 Jan 2024 23:60:00 GMT",
        "Mon, 01 Jan 2024 23:59:60 GMT",
        "Mon, 01 Jan 2024 23:59:59 UTC",
        "Mon, 1 Jan 2024 23:59:59 GMT",
        "Mon, 01 Jan 2024 23:59:59 GMT,",
        "Mon, 01 Jan 2024 23:59:59 GMT extra",
        "Mon, +1 Jan 2024 00:00:00 GMT",
        "Mon, 01 Jan 2024 00:00:00\tGMT",
    ] {
        rejected(&format!("Expires: {date}"));
    }
}

#[test]
fn cache_fields_are_bounded_even_though_nothing_is_stored() {
    for field in [
        "Cache-Control: no-store",
        "Cache-Control: private, no-cache, max-age=0, must-revalidate",
        "Cache-Control: max-age=2147483647",
        "Age: 999999999",
        "Age: 2147483646",
        "Age: 2147483647",
        "Age: 0",
        "ETag: \"a\"",
    ] {
        accepted(field);
    }
    for field in [
        "Cache-Control: max-age=2147483648",
        "Cache-Control: max-age=-1",
        "Cache-Control: max-age=",
        "Cache-Control: max-age=\"30\"",
        "Cache-Control: max-age=10, MAX-age=20",
        "Cache-Control: private, public",
        "Cache-Control: no-store, public",
        "Cache-Control: public,,must-revalidate",
        "Cache-Control: no-cache=Set-Cookie",
        "Cache-Control: public, future-policy",
        "Cache-Control: public,",
        "Age: 2147483648",
        "Age: +1",
        "Age: 00000000000",
        "ETag: w/\"test\"",
        "ETag: \"test\", \"other\"",
        "ETag: \"a b\"",
        "ETag: *",
    ] {
        rejected(field);
    }
}

#[test]
fn product_and_policy_values_use_closed_grammars() {
    for size in [1, 255, 256] {
        accepted(&format!("Server: \t{} \t", "x".repeat(size)));
    }
    rejected(&format!("Server: {}", "x".repeat(257)));
    for policy in ["no-referrer", "same-origin", "strict-origin"] {
        accepted(&format!("Referrer-Policy: {policy}"));
    }
    for field in [
        "Server: a (comment)",
        "Server: a/",
        "Server: /b",
        "Server: a/b/c",
        "Server: a\tb",
        "Server: a,b",
        "Vary: *",
        "Vary: Cookie",
        "Vary: Accept-Encoding, Authorization",
        "Referrer-Policy: unsafe-url",
        "Referrer-Policy: no-referrer, same-origin",
        "Referrer-Policy: future-policy",
    ] {
        rejected(field);
    }
}

#[test]
fn known_metadata_does_not_absorb_a_second_policy_or_framing_instruction() {
    for forbidden in [
        "Set-Cookie: k=v",
        "Strict-Transport-Security: max-age=1",
        "Content-Security-Policy: default-src 'none'",
        "X-Frame-Options: DENY",
        "Future-Required-Policy: enforce",
    ] {
        rejected(&format!("{}\r\n{forbidden}", FIELDS.join("\r\n")));
    }
    for framing in ["Content-Length: 1", "Transfer-Encoding: chunked"] {
        let fields = format!("{}\r\n{framing}", FIELDS.join("\r\n"));
        assert_eq!(
            classify(200, &fields).unwrap_err(),
            StaticError::Framing(resources::HttpError::InvalidFraming)
        );
    }
}
