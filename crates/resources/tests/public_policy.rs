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
    let head = format!("HTTP/1.1 {status} Test\r\n{fields}\r\nContent-Length: 1\r\n\r\nx");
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
fn unsupported_requirements_or_ambiguous_metadata_refuse_content() {
    for field in [
        "Content-Security-Policy: sandbox allow-scripts",
        "Content-Disposition: attachment",
        "Content-Type: text/html",
        "Content-Range: bytes 0-1/10",
        "Refresh: 0",
        "Location: /other",
        "X-Content-Type-Options: unknown",
        "Required-Policy: something",
    ] {
        assert!(open(field).is_err(), "{field}");
    }
    let mut broker = Broker::public();
    broker
        .navigate(
            None,
            Intent::Live,
            Url::parse("https://docs.example.org/").unwrap(),
        )
        .unwrap();
    let redirect = answer(
        &mut broker,
        302,
        "Content-Type: text/plain\r\nLocation: /next",
    );
    assert_eq!(
        redirect.unwrap_err(),
        BrokerError::Response(StaticError::MediaType)
    );
    assert!(broker.dispatch().is_none());
}

#[test]
fn policies_intersect_before_lookup_and_while_following_redirects() {
    let (mut broker, id) = open("Content-Security-Policy: default-src 'none'; style-src *; style-src-elem https://docs.example.org/assets/; img-src 'self'; img-src *\r\nContent-Security-Policy: style-src 'self', img-src 'none'; sandbox allow-same-origin").unwrap();
    for (kind, name) in [(Image, "assets/img"), (Style, "other"), (Style, "assets")] {
        assert_eq!(broker.enqueue(id, kind, name), Err(BrokerError::Forbidden));
        assert!(broker.dispatch().is_none());
    }
    broker.enqueue(id, Style, "/assets/a.css").unwrap();
    // CSP ignores path on a redirect. The broker still checks the origin.
    answer(&mut broker, 302, "Location: /moved").unwrap();
    assert!(answer(&mut broker, 302, "Location: https://other.test/x").is_err());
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
    for field in [
        "Required-Policy: unknown",
        "Refresh: 0",
        "Location: /extra",
        "X-Content-Type-Options: nosniff\r\nX-Content-Type-Options: nosniff",
    ] {
        broker.enqueue(doc, Style, "sheet").unwrap();
        let fields = format!("Location: /next\r\n{field}");
        let expected = if field.starts_with("Location") {
            StaticError::Location
        } else {
            StaticError::Policy
        };
        assert_eq!(
            answer(&mut broker, 302, &fields).unwrap_err(),
            BrokerError::Response(expected)
        );
        assert!(broker.dispatch().is_none());
    }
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
    // One HTML byte, four rejected explanations, one redirect and one
    // partial body remain charged, even though no sheet reached the page.
    assert_eq!(broker.decoded_bytes(doc), Ok(7));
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
    assert_eq!(broker.decoded_bytes(doc), Ok(8));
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
