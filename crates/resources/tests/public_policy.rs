use resources::Subresource::{Image, Style};
use resources::broker::{Broker, BrokerError, Completion, DocumentId, Intent};
use resources::{StaticError, Url};

#[path = "public_policy/cache.rs"]
mod cache;

fn answer(broker: &mut Broker, status: u16, fields: &str) -> Result<Completion, BrokerError> {
    let work = broker.dispatch().unwrap();
    let pin = broker.pin(work.ticket, &["93.184.216.34".parse().unwrap()])?;
    let bytes = String::from_utf8(pin.serialize()).unwrap();
    assert!(!bytes.contains("Cookie") && !bytes.contains("Referer") && !bytes.contains("secret"));
    // A picture is recognized by its first bytes, not by its label.
    let body = if fields.contains("image/") {
        "GIF89a"
    } else {
        "x"
    };
    let size = body.len();
    let head =
        format!("HTTP/1.1 {status} Test\r\n{fields}\r\nContent-Length: {size}\r\n\r\n{body}");
    broker.push(work.ticket, head.as_bytes())?;
    broker.finish(work.ticket)
}

fn open(fields: &str) -> Result<(Broker, DocumentId), BrokerError> {
    let mut broker = Broker::public();
    let url = Url::parse("https://docs.example.org/").unwrap();
    let id = broker.navigate(None, Intent::Live, url)?.document();
    answer(
        &mut broker,
        200,
        &format!("Content-Type: text/html\r\n{fields}"),
    )?;
    Ok((broker, id))
}

#[test]
fn inert_values_generate_no_state_or_requests() {
    let fields = [
        "Strict-Transport-Security: max-age=600",
        "Set-Cookie: secret=a",
        "Set-Cookie: secret=b",
        "Content-Security-Policy-Report-Only: default-src 'none'",
        "Referrer-Policy: unsafe-url",
        "Permissions-Policy: payment=()",
        "X-Frame-Options: DENY",
        "Cross-Origin-Resource-Policy: same-origin",
        "Cross-Origin-Embedder-Policy: require-corp",
        "Cross-Origin-Opener-Policy: same-origin",
        "Alt-Svc: h3=\":443\"",
        "NEL: {}",
        "Report-To: {}",
        "Server-Timing: origin",
        "Vary: *",
        "Age: 80",
        "Via: 1.1 test",
        "Link: </other>; rel=preload",
        "X-Example: value",
    ];
    let (mut broker, id) = open(&fields.join("\r\n")).unwrap();
    assert!(broker.dispatch().is_none());
    broker.enqueue(id, Image, "img").unwrap();
    answer(&mut broker, 200, "Content-Type: image/png").unwrap();
    assert!(broker.dispatch().is_none());
}

#[test]
fn fields_without_a_feature_here_ask_for_nothing() {
    for field in [
        "Content-Security-Policy: sandbox allow-scripts",
        "Content-Disposition: inline; filename=a.html",
        "Content-Range: bytes 0-1/10",
        "Refresh: 0;url=/other",
        "Location: /other",
        "X-Content-Type-Options: unknown",
        "Required-Policy: something",
        "Set-Cookie: name=caf\u{e9}",
    ] {
        let (mut broker, _) = open(field).unwrap();
        assert!(broker.dispatch().is_none(), "{field}");
    }
    assert_eq!(
        open("Content-Disposition: ATTACHMENT; filename=a.html").err(),
        Some(BrokerError::Response(StaticError::Policy))
    );
}

fn page(status: u16, head: &str, body: &[u8]) -> Result<Vec<u8>, BrokerError> {
    let mut broker = Broker::public();
    let url = Url::parse("https://docs.example.org/").unwrap();
    broker.navigate(None, Intent::Live, url).unwrap();
    let work = broker.dispatch().unwrap();
    broker.pin(work.ticket, &["93.184.216.34".parse().unwrap()])?;
    let head = format!("HTTP/1.1 {status}\r\n{head}\r\n");
    broker.push(work.ticket, &[head.as_bytes(), body].concat())?;
    match broker.finish(work.ticket)? {
        Completion::Loaded(page) => Ok(page.body),
        _ => panic!("expected a page"),
    }
}

#[test]
fn text_and_error_pages_are_shown_and_other_files_are_not() {
    let html = "Content-Type: text/html\r\n";
    assert_eq!(page(404, html, b"<p>gone").unwrap(), b"<p>gone");
    assert_eq!(
        page(503, html, b""),
        Err(BrokerError::Response(StaticError::Status(503)))
    );
    let text = page(
        200,
        "Content-Type: text/plain; charset=latin1\r\n",
        b"a<b>&\xe9",
    )
    .unwrap();
    assert!(
        String::from_utf8(text)
            .unwrap()
            .ends_with("a&lt;b>&amp;\u{e9}")
    );
    assert_eq!(
        page(200, "", b" <!DOCTYPE html>x").unwrap(),
        b" <!DOCTYPE html>x"
    );
    for head in [
        "Content-Type: application/pdf\r\n",
        "Content-Type: image/png\r\n",
        "",
    ] {
        assert_eq!(
            page(200, head, b"\x89PNG"),
            Err(BrokerError::Response(StaticError::MediaType)),
            "{head}"
        );
    }
}

#[test]
fn a_body_without_a_length_runs_to_the_authenticated_close() {
    assert_eq!(
        page(200, "Content-Type: text/html\r\n", b"open").unwrap(),
        b"open"
    );
    let chunked = "Content-Type: text/html\r\nContent-Length: 9\r\nTransfer-Encoding: chunked\r\n";
    let body = b"2\r\nok\r\n0\r\nX-Late: 1\r\n\r\n";
    assert_eq!(page(200, chunked, body).unwrap(), b"ok");
    // A cut chunk is still a cut chunk.
    assert!(page(200, chunked, b"5\r\nok").is_err());
    assert!(page(200, "Content-Length: 1\r\nContent-Length: 2\r\n", b"ok").is_err());
}

#[test]
fn policies_intersect_before_lookup_and_while_following_redirects() {
    let (mut broker, id) = open("Content-Security-Policy: default-src 'none'; style-src *; style-src-elem https://docs.example.org/assets/; img-src 'self'; img-src *\r\nContent-Security-Policy: style-src 'self', img-src 'none'; sandbox allow-same-origin").unwrap();
    for (kind, name) in [(Image, "assets/img"), (Style, "other"), (Style, "assets")] {
        assert_eq!(broker.enqueue(id, kind, name), Err(BrokerError::Forbidden));
        assert!(broker.dispatch().is_none());
    }
    broker.enqueue(id, Style, "/assets/a.css").unwrap();
    // CSP ignores path on a redirect but still names the page's own origin.
    answer(&mut broker, 302, "Location: /moved").unwrap();
    assert_eq!(
        answer(&mut broker, 302, "Location: https://other.test/x").unwrap_err(),
        BrokerError::Forbidden
    );
    assert!(broker.dispatch().is_none());
}

#[test]
fn integrity_and_fallback_never_turn_into_exceptions() {
    let (mut broker, id) = open("Integrity-Policy: blocked-destinations=(style)\r\nContent-Security-Policy: default-src 'self'").unwrap();
    assert_eq!(broker.enqueue(id, Style, "/a"), Err(BrokerError::Forbidden));
    broker.enqueue(id, Image, "/b").unwrap();
    assert_eq!(broker.dispatch().unwrap().kind, Some(Image));
}

#[test]
fn inline_rules_keep_the_first_directive_and_intersect_policies() {
    for (policy, expected) in [
        ("default-src *", 3),
        ("style-src 'unsafe-inline'; style-src-elem 'none'", 1),
        ("style-src-attr 'none'; style-src-attr 'unsafe-inline'", 2),
        ("style-src-elem 'unsafe-inline'; style-src 'none'", 2),
        ("style-src 'unsafe-inline' 'nonce-xyz'", 3),
        ("style-src 'sha256-abc=' 'unsafe-inline'", 3),
        ("default-src 'none'; style-src 'UNSAFE-INLINE'", 0),
        ("style-src-elem 'none', style-src-attr 'none'", 3),
        (
            "style-src-elem 'none'\r\nContent-Security-Policy: style-src-attr 'none'",
            3,
        ),
    ] {
        let (broker, id) = open(&format!("Content-Security-Policy: {policy}")).unwrap();
        assert_eq!(broker.style_blocks(id), Ok(expected), "{policy}");
    }
}

#[test]
fn sources_are_specific_to_scheme_host_port_and_path() {
    for (source, expected) in [
        ("*.example.org:443/a", true),
        ("https://docs.example.org:8443", false),
        ("https://docs.example.org/asset/", false),
        ("https://*.docs.example.org", false),
        ("https://docs.example.org/A", false),
        ("'self'", true),
        ("https:", true),
        ("data:", false),
        ("", false),
    ] {
        let (mut broker, id) = open(&format!("Content-Security-Policy: img-src {source}")).unwrap();
        assert_eq!(
            broker.enqueue(id, Image, "a?v=1").is_ok(),
            expected,
            "{source}"
        );
        assert_eq!(broker.dispatch().is_some(), expected);
    }
}

#[test]
fn rejected_and_cancelled_hops_never_replace_the_document_policy() {
    let (mut broker, doc) =
        open("Content-Security-Policy: img-src 'none'; style-src 'self'").unwrap();
    broker.enqueue(doc, Style, "sheet").unwrap();
    let two = "Location: /next\r\nLocation: /extra";
    assert_eq!(
        answer(&mut broker, 302, two).unwrap_err(),
        BrokerError::Response(StaticError::Location)
    );
    assert!(broker.dispatch().is_none());
    let id = broker.enqueue(doc, Style, "again").unwrap();
    answer(
        &mut broker,
        307,
        "Location: /next\r\nContent-Security-Policy: img-src *",
    )
    .unwrap();
    let hop = broker.dispatch().unwrap().ticket;
    assert_eq!(hop.request(), id);
    broker
        .pin(hop, &["93.184.216.34".parse().unwrap()])
        .unwrap();
    let body = b"HTTP/1.1 200 Test\r\nContent-Type: text/css\r\nContent-Length: 2\r\n\r\na";
    assert!(!broker.push(hop, body).unwrap());
    broker.cancel(id).unwrap();
    assert_eq!(broker.push(hop, b"b"), Err(BrokerError::Stale));
    assert_eq!(broker.finish(hop).unwrap_err(), BrokerError::Stale);
    // One HTML byte, one rejected explanation, one redirect and one
    // partial body remain charged, even though no sheet reached the page.
    assert_eq!(broker.decoded_bytes(doc), Ok(4));
    assert_eq!(broker.style_blocks(doc), Ok(3));
    assert_eq!(
        broker.enqueue(doc, Image, "blocked"),
        Err(BrokerError::Forbidden)
    );
    assert!(broker.dispatch().is_none());
    broker.enqueue(doc, Style, "fresh").unwrap();
    assert!(matches!(
        answer(&mut broker, 200, "Content-Type: text/css"),
        Ok(Completion::Loaded(_))
    ));
    assert_eq!(broker.decoded_bytes(doc), Ok(5));
}

#[test]
fn only_an_unrestricted_current_document_can_offer_a_search() {
    let (mut broker, id) = open("Content-Security-Policy: default-src 'none'").unwrap();
    assert_eq!(broker.permits_search(id), Ok(true));
    broker.close(id).unwrap();
    assert!(broker.permits_search(id).is_err());
    for field in [
        "Content-Security-Policy: form-action 'none'",
        "Content-Security-Policy: img-src *, FoRm-AcTiOn 'self'",
        "Content-Security-Policy: default-src *\r\nContent-Security-Policy: form-action https:",
        "Content-Security-Policy: sandbox allow-same-origin",
        "X-Webkit-CSP: default-src 'none'",
    ] {
        let (broker, id) = open(field).unwrap();
        assert_eq!(broker.permits_search(id), Ok(false), "{field}");
    }
}
