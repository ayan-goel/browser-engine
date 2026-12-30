//! Only supplied bytes and addresses. A candidate is a header result,
//! never permission to load or execute a document.
use InlineScripts::{Blocked, Candidate};
use resources::broker::{Broker, BrokerError, Completion, InlineScripts, Intent};
use resources::{Subresource, Url};

fn answer(broker: &mut Broker, status: u16, headers: &str) -> Result<Completion, BrokerError> {
    let ticket = broker.dispatch().unwrap().ticket;
    broker.pin(ticket, &["93.184.216.34".parse().unwrap()])?;
    let bytes = format!("HTTP/1.1 {status} Test\r\n{headers}\r\nContent-Length: 1\r\n\r\nx");
    broker.push(ticket, bytes.as_bytes())?;
    broker.finish(ticket)
}

fn url() -> Url {
    Url::parse("https://docs.example.org/").unwrap()
}

fn check(fields: &str, expected: InlineScripts) {
    let mut broker = Broker::public();
    let id = broker
        .navigate(None, Intent::Live, url())
        .unwrap()
        .document();
    answer(
        &mut broker,
        200,
        &format!("{fields}Content-Type: text/html"),
    )
    .unwrap();
    assert_eq!(broker.inline_script_policy(id), Ok(expected), "{fields}");
    assert!(broker.dispatch().is_none());
}

#[test]
fn only_explicit_unrestricted_inline_lists_can_clear_a_script_directive() {
    check("", Candidate);
    check(
        "Content-Security-Policy-Report-Only: script-src 'none'\r\n",
        Candidate,
    );
    for (csp, expected) in [
        ("script-src 'none'", Blocked),
        ("script-src", Blocked),
        ("default-src *", Blocked),
        ("script-src 'self'", Blocked),
        ("default-src 'none'; script-src 'unsafe-inline'", Candidate),
        (
            "script-src 'none'; script-src-elem 'unsafe-inline' 'self'",
            Candidate,
        ),
        (
            "script-src-elem 'none'; script-src 'unsafe-inline'",
            Blocked,
        ),
        ("SCRIPT-SRC-ELEM 'UnSaFe-InLiNe'", Candidate),
        ("script-src 'none'; script-src 'unsafe-inline'", Blocked),
        ("script-src 'unsafe-inline'; script-src 'none'", Candidate),
        ("style-src 'none'; img-src 'none'", Candidate),
        (
            "script-src-attr 'unsafe-inline'; default-src 'none'",
            Blocked,
        ),
        ("script-src 'unsafe-inline', script-src 'none'", Blocked),
        ("sandbox allow-same-origin", Blocked),
        ("sandbox allow-same-origin allow-scripts", Blocked),
        ("trusted-types default", Blocked),
        ("require-trusted-types-for 'script'", Blocked),
        ("unknown-mandatory-policy x", Blocked),
    ] {
        check(&format!("Content-Security-Policy: {csp}\r\n"), expected);
    }
    for token in [
        "'nonce-test'",
        "'sha256-test'",
        "'strict-dynamic'",
        "'unsafe-eval'",
        "*",
        "'none'",
        "https:",
        "'sha512-'",
    ] {
        check(
            &format!("Content-Security-Policy: script-src 'unsafe-inline' {token}\r\n"),
            Blocked,
        );
    }
}

#[test]
fn every_header_can_veto_but_no_style_permission_can_grant_scripts() {
    for field in [
        "Integrity-Policy: blocked-destinations=(script)",
        "Content-Security-Policy: script-src 'none'",
        "X-CONTENT-Security-Policy: script-src 'none'",
        "x-webkit-csp: script-src 'none'",
    ] {
        for fields in [
            format!("{field}\r\nContent-Security-Policy: script-src 'unsafe-inline'\r\n"),
            format!("Content-Security-Policy: script-src 'unsafe-inline'\r\n{field}\r\n"),
        ] {
            check(&fields, Blocked);
        }
    }
    let mut broker = Broker::public();
    let doc = broker
        .navigate(None, Intent::Live, url())
        .unwrap()
        .document();
    answer(&mut broker,200,"Content-Type: text/html\r\nContent-Security-Policy: script-src 'none'; style-src 'unsafe-inline' 'self'").unwrap();
    assert_eq!(broker.style_blocks(doc), Ok(0));
    assert_eq!(broker.inline_script_policy(doc), Ok(Blocked));
    broker
        .enqueue(doc, Subresource::Style, "sheet.css")
        .unwrap();
    answer(
        &mut broker,
        200,
        "Content-Type: text/css\r\nContent-Security-Policy: script-src 'unsafe-inline'",
    )
    .unwrap();
    assert_eq!(broker.inline_script_policy(doc), Ok(Blocked));
}

#[test]
fn no_result_survives_a_replacement_or_precedes_final_html() {
    let mut broker = Broker::public();
    let first = broker
        .navigate(None, Intent::Live, url())
        .unwrap()
        .document();
    assert_eq!(
        broker.inline_script_policy(first),
        Err(BrokerError::NotReady)
    );
    answer(
        &mut broker,
        302,
        "Location: /next\r\nContent-Security-Policy: script-src 'unsafe-inline'",
    )
    .unwrap();
    assert_eq!(
        broker.inline_script_policy(first),
        Err(BrokerError::NotReady)
    );
    answer(
        &mut broker,
        200,
        "Content-Type: text/html\r\nContent-Security-Policy: script-src 'none'",
    )
    .unwrap();
    assert_eq!(broker.inline_script_policy(first), Ok(Blocked));
    let second = broker
        .navigate(Some(first), Intent::Live, url())
        .unwrap()
        .document();
    assert_eq!(broker.inline_script_policy(first), Err(BrokerError::Stale));
    answer(&mut broker, 200, "Content-Type: text/html").unwrap();
    assert_eq!(broker.inline_script_policy(second), Ok(Candidate));
    let third = broker.navigate(Some(second), Intent::Live, url()).unwrap();
    assert_eq!(broker.inline_script_policy(second), Err(BrokerError::Stale));
    broker.cancel(third).unwrap();
    assert_eq!(
        broker.inline_script_policy(third.document()),
        Err(BrokerError::Stale)
    );
    let fourth = broker
        .navigate(None, Intent::Live, url())
        .unwrap()
        .document();
    assert!(answer(&mut broker, 200, "Content-Type: application/zip").is_err());
    assert_eq!(broker.inline_script_policy(fourth), Err(BrokerError::Stale));
}

#[test]
fn controlled_transport_and_default_policy_are_closed() {
    assert_eq!(InlineScripts::default(), Blocked);
    let mut broker = Broker::default();
    let page = Url::parse("https://fixture.test/").unwrap();
    let doc = broker
        .navigate(None, Intent::Controlled, page)
        .unwrap()
        .document();
    answer(&mut broker, 200, "Content-Type: text/html").unwrap();
    assert_eq!(broker.inline_script_policy(doc), Ok(Blocked));
}

#[test]
fn a_candidate_cannot_relax_styles_or_add_request_authority() {
    let mut broker = Broker::public();
    let doc = broker
        .navigate(None, Intent::Live, url())
        .unwrap()
        .document();
    answer(&mut broker, 200, "Content-Type: text/html\r\nContent-Security-Policy: default-src 'none'; script-src-elem 'unsafe-inline'").unwrap();
    assert_eq!(broker.inline_script_policy(doc), Ok(Candidate));
    assert_eq!(broker.style_blocks(doc), Ok(3));
    for role in [Subresource::Style, Subresource::Image] {
        assert_eq!(
            broker.enqueue(doc, role, "/asset"),
            Err(BrokerError::Forbidden)
        );
    }
    for intent in [Intent::Callback, Intent::Submission] {
        assert_eq!(
            broker.navigate(Some(doc), intent, url()),
            Err(BrokerError::Denied)
        );
    }
    assert!(broker.dispatch().is_none());
    broker.close(doc).unwrap();
    assert_eq!(broker.inline_script_policy(doc), Err(BrokerError::Stale));
}
