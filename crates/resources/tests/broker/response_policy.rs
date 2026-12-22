use super::*;

fn respond(
    broker: &mut Broker,
    status: u16,
    fields: &str,
    body: &[u8],
) -> Result<Completion, BrokerError> {
    let ticket = dispatch(broker);
    let mut head = format!("HTTP/1.1 {status} Test\r\n{fields}\r\n");
    if status != 204 {
        head.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    head.push_str("\r\n");
    broker.push(ticket, head.as_bytes()).unwrap();
    // Split even the byte order mark across reads to check the completed body.
    for byte in body.chunks(1) {
        broker.push(ticket, byte).unwrap();
    }
    let result = broker.finish(ticket);
    assert_eq!(broker.check_pinned(ticket), Err(BrokerError::Stale));
    result
}

#[test]
fn redirect_declarations_must_be_unambiguous_before_requeuing() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    for value in [
        "",
        "text/html, text/css",
        "text/html; charset=utf-8; charset=utf-16",
        "image/png; charset=utf-8",
        "application/octet-stream",
    ] {
        broker.enqueue(doc, Subresource::Style, "a").unwrap();
        let fields = format!("Location: /next\r\nContent-Type: {value}");
        assert_eq!(
            respond(&mut broker, 307, &fields, b"x").unwrap_err(),
            BrokerError::Response(StaticError::MediaType)
        );
        assert!(broker.dispatch().is_none());
    }

    let id = broker.enqueue(doc, Subresource::Style, "b").unwrap();
    let fields = "Content-Type: text/html\r\nLocation: /next";
    assert!(matches!(
        respond(&mut broker, 307, fields, b"x"),
        Ok(Completion::Redirect(_))
    ));
    let next = broker.dispatch().unwrap();
    assert_eq!(next.kind, Some(Subresource::Style));
    assert_eq!(next.ticket.request(), id);
    assert_eq!(broker.decoded_bytes(doc), Ok(6));
    broker.pin(next.ticket, &[ANSWER]).unwrap();
    broker.push(next.ticket, HTML).unwrap();
    assert_eq!(
        broker.finish(next.ticket).unwrap_err(),
        BrokerError::Response(StaticError::MediaType)
    );
    assert!(broker.dispatch().is_none());
}

#[test]
fn unsupported_byte_order_marks_retire_the_document_before_discovery() {
    for body in [b"\xfe\xff\x00p", b"\xff\xfep\x00"] {
        let mut broker = Broker::default();
        let doc = start(&mut broker, "a").document();
        let fields = "Content-Type: text/html; charset=UTF-8";
        assert_eq!(
            respond(&mut broker, 200, fields, body).unwrap_err(),
            BrokerError::Response(StaticError::MediaType)
        );
        assert_eq!(
            broker.enqueue(doc, Subresource::Style, "a"),
            Err(BrokerError::Stale)
        );
        assert!(broker.dispatch().is_none());
    }
}

#[test]
fn compressed_sheet_checks_decoded_mark_and_keeps_the_base_usable() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    broker.enqueue(doc, Subresource::Style, "first").unwrap();
    // One zlib stream containing a UTF-16BE mark and the letter p.
    let coded = [120, 156, 251, 247, 159, 161, 0, 0, 7, 105, 2, 110];
    let fields = "Content-Type: text/css\r\nContent-Encoding: deflate";
    assert_eq!(
        respond(&mut broker, 200, fields, &coded).unwrap_err(),
        BrokerError::Response(StaticError::MediaType)
    );
    assert_eq!(broker.decoded_bytes(doc), Ok(4));
    assert!(broker.dispatch().is_none());

    let id = broker.enqueue(doc, Subresource::Style, "next").unwrap();
    let css = b"\xef\xbb\xbfp{}";
    let loaded = respond(&mut broker, 200, "Content-Type: text/css", css).unwrap();
    let Completion::Loaded(sheet) = loaded else {
        panic!("expected a stylesheet");
    };
    assert_eq!(sheet.request, id);
    assert_eq!(sheet.body, css);
}

#[test]
fn terminal_status_never_publishes_fields_or_starts_a_new_hop() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    for code in 201..=599 {
        if matches!(code, 301 | 302 | 303 | 307 | 308) {
            continue;
        }
        broker.enqueue(doc, Subresource::Image, "i").unwrap();
        let fields =
            "Location: /next\r\nContent-Type: image/png\r\nContent-Security-Policy: sandbox";
        assert_eq!(
            respond(&mut broker, code, fields, b"").unwrap_err(),
            BrokerError::Response(StaticError::Status(code))
        );
        assert!(broker.dispatch().is_none());
    }
}

#[test]
fn mandatory_policy_or_insecure_target_permits_no_followup() {
    let mut broker = Broker::default();
    for (status, fields) in [
        (
            200,
            "Content-Type: text/html\r\ncOnTeNt-SeCuRiTy-PoLiCy: img-src 'none'",
        ),
        (
            302,
            "Location: /next\r\nIntegrity-Policy: blocked-destinations=(style)",
        ),
    ] {
        let doc = start(&mut broker, "a").document();
        assert_eq!(
            respond(&mut broker, status, fields, b"x").unwrap_err(),
            BrokerError::Response(StaticError::Policy)
        );
        assert_eq!(
            broker.enqueue(doc, Subresource::Image, "i"),
            Err(BrokerError::Stale)
        );
        assert!(broker.dispatch().is_none());
    }

    let doc = ready(&mut broker, "a");
    for kind in [Subresource::Image, Subresource::Style] {
        let insecure = "http://a.example.org/next";
        let denied = BrokerError::Request(RequestError::Url(UrlError::UnsupportedScheme));
        assert_eq!(broker.enqueue(doc, kind, insecure), Err(denied));
        broker.enqueue(doc, kind, "ok").unwrap();
        let fields = format!("Location: {insecure}");
        assert_eq!(respond(&mut broker, 308, &fields, b"").unwrap_err(), denied);
        assert!(broker.dispatch().is_none());
    }
}

#[test]
fn image_metadata_cannot_neutralize_an_unsupported_policy() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    for policy in [
        "Content-Security-Policy: default-src 'none'",
        "Cross-Origin-Embedder-Policy: require-corp",
        "Cross-Origin-Resource-Policy: same-origin",
        "Permissions-Policy: camera=()",
    ] {
        broker.enqueue(doc, Subresource::Image, "a").unwrap();
        let fields = format!("Content-Type: image/png\r\nCache-Control: no-store\r\n{policy}");
        assert_eq!(
            respond(&mut broker, 200, &fields, b"x").unwrap_err(),
            BrokerError::Response(StaticError::Policy)
        );
        assert!(broker.dispatch().is_none());
    }
    assert_eq!(broker.decoded_bytes(doc), Ok(4));
}
