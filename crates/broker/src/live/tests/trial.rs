//! The trial's address rule over the private pipe. The evidence is stood in
//! for by the private test root, since ordinary builds cannot make any.
use super::super::trial::{Scope, serve};
use super::*;
use resources::Subresource;
use resources::broker::Dispatch;
use std::cell::Cell;

const DENIED: u8 = 0x40 | 9;
const POLICY: u8 = 0x40 | 11;
const CERTIFICATE: u8 = 0x40 | 15;

fn frame(kind: u8, sequence: u64, target: &str) -> Vec<u8> {
    let mut bytes = vec![b'B', b'R', 3, kind];
    for id in [7u64, 3, sequence] {
        bytes.extend(id.to_le_bytes());
    }
    bytes.extend((target.len() as u32).to_le_bytes());
    bytes.extend(target.as_bytes());
    bytes
}

fn scope() -> Scope {
    Scope::new("fixture.test", "/read").unwrap()
}

/// Asks for one document. Returns the reply tag, the evidence checks and the
/// lookups. A connection fails the test.
fn ask(target: &str) -> (u8, usize, Vec<String>) {
    let listener = listen();
    listener.set_nonblocking(true).unwrap();
    let mut io = local(&listener, &|| false);
    let (scope, checks) = (scope(), Cell::new(0));
    let admit = |work: &Dispatch| {
        scope.admit(work, || {
            checks.set(checks.get() + 1);
            Err(tls::Error::Certificate)
        })
    };
    let mut output = Vec::new();
    let input = frame(1, 1, target);
    serve(
        [7, 3],
        &input[..],
        &mut output,
        &|| false,
        plausible,
        admit,
        &mut io,
    )
    .unwrap();
    assert!(io.pins.is_empty() && listener.accept().is_err());
    (output[3], checks.get(), io.lookups)
}

#[test]
fn only_the_exact_page_is_even_checked_and_refused_evidence_stops_the_lookup() {
    assert_eq!(ask("https://fixture.test/read"), (CERTIFICATE, 1, vec![]));
    for other in [
        "https://fixture.test/",
        "https://fixture.test/read/",
        "https://fixture.test/Read",
        "https://fixture.test/read?q=3",
        "https://fixture.test/read%2f",
        "https://fixture.test:8443/read",
        "https://www.fixture.test/read",
        "https://example.org/read",
    ] {
        assert_eq!(ask(other), (POLICY, 0, vec![]), "{other}");
    }
    // The public contract still refuses these before the trial's rule.
    for denied in ["http://fixture.test/read", "https://127.0.0.1/read"] {
        assert_eq!(ask(denied), (DENIED, 0, vec![]), "{denied}");
    }
}

#[test]
fn same_origin_sheets_and_images_are_the_only_other_loads() {
    let scope = scope();
    let admits = |kind, url: &str| {
        let work = Dispatch {
            ticket: plan(&mut Broker::public()),
            url: Url::parse(url).unwrap(),
            kind,
        };
        scope.admit(&work, || Ok(tls::Trust::Mozilla)).is_ok()
    };
    for kind in [Subresource::Style, Subresource::Image] {
        assert!(admits(Some(kind), "https://fixture.test/any/file?v=2"));
        for other in [
            "https://cdn.fixture.test/file",
            "https://fixture.test:444/file",
            "https://example.org/file",
        ] {
            assert!(!admits(Some(kind), other), "{other}");
        }
    }
    assert!(admits(None, "https://fixture.test/read"));
    assert!(!admits(None, "https://fixture.test/any/file"));
}

#[test]
fn one_document_attempt_even_if_the_first_evidence_check_fails() {
    let scope = scope();
    let work = Dispatch {
        ticket: plan(&mut Broker::public()),
        url: Url::parse("https://fixture.test/read").unwrap(),
        kind: None,
    };
    assert!(scope.admit(&work, || Err(tls::Error::Certificate)).is_err());
    let again = scope.admit(&work, || panic!("A second document reached evidence"));
    assert!(matches!(again, Err(Error::Broker(BrokerError::Forbidden))));
}

#[test]
fn the_page_loads_and_its_foreign_image_is_refused_without_a_lookup() {
    let listener = listen();
    let mut io = local(&listener, &|| false);
    let peer = Peer::new(false, true);
    let root = peer.root.clone();
    let server = answer(listener, peer);
    let scope = scope();
    let admit = |work: &Dispatch| scope.admit(work, || Ok(tls::Trust::Explicit(&root)));
    let input = [
        frame(1, 1, "https://fixture.test/read"),
        frame(3, 2, "https://example.org/a.png"),
    ]
    .concat();
    let mut output = Vec::new();
    serve(
        [7, 3],
        &input[..],
        &mut output,
        &|| false,
        plausible,
        admit,
        &mut io,
    )
    .unwrap();
    assert!(
        server
            .join()
            .unwrap()
            .starts_with(b"GET /read HTTP/1.1\r\n")
    );
    assert_eq!(io.lookups, ["fixture.test"]);
    // An HTML reply, then a bodiless policy refusal under the image role.
    // The page's headers let its inline scripts run. The trial has no worker
    // for them and its own rules refuse every script file.
    assert!((0x40 | 40..=0x40 | 43).contains(&output[3]));
    assert_eq!(output[output.len() - 29], 0xc0 | 11);
}

#[test]
fn a_redirected_document_is_refused_before_a_second_lookup() {
    // Even another path on the approved name was never approved.
    let reply = b"HTTP/1.1 302 Found\r\nLocation: /next\r\nContent-Length: 0\r\n\r\n";
    let listener = listen();
    let mut io = local(&listener, &|| false);
    let peer = Peer::new(false, true);
    let root = peer.root.clone();
    let server = local::answer_with(listener, peer, reply);
    let (scope, checks) = (scope(), Cell::new(0));
    let admit = |work: &Dispatch| {
        scope.admit(work, || {
            checks.set(checks.get() + 1);
            Ok(tls::Trust::Explicit(&root))
        })
    };
    let mut output = Vec::new();
    let input = frame(1, 1, "https://fixture.test/read");
    serve(
        [7, 3],
        &input[..],
        &mut output,
        &|| false,
        plausible,
        admit,
        &mut io,
    )
    .unwrap();
    assert!(
        server
            .join()
            .unwrap()
            .starts_with(b"GET /read HTTP/1.1\r\n")
    );
    assert_eq!((output[3], checks.get()), (POLICY, 1));
    assert_eq!((io.lookups.len(), io.pins.len()), (1, 1));
}

#[test]
fn an_implausible_driver_clock_stops_before_the_evidence() {
    let listener = listen();
    let mut io = local(&listener, &|| false);
    let admit = |_: &Dispatch| panic!("No evidence is read at this time.");
    let mut output = Vec::new();
    let input = frame(1, 1, "https://fixture.test/read");
    let wall = || UNIX_EPOCH;
    serve(
        [7, 3],
        &input[..],
        &mut output,
        &|| false,
        wall,
        admit,
        &mut io,
    )
    .unwrap();
    assert_eq!(output[3], CERTIFICATE);
    assert!(io.lookups.is_empty() && io.pins.is_empty());
}

#[test]
fn an_approved_address_has_one_spelling() {
    assert!(Scope::new("fixture.test", "/").is_some());
    for (host, path) in [
        ("Fixture.test", "/read"),
        ("fixture.test:443", "/read"),
        ("fixture.test", "read"),
        ("fixture.test", ""),
        ("fixture.test", "/a/../read"),
        ("fixture.test", "/read?q=3"),
        ("fixture.test", "/read#here"),
        ("fixture.test/x", "/read"),
        ("user@fixture.test", "/read"),
        ("127.0.0.1", "/read"),
        ("", "/read"),
    ] {
        assert!(Scope::new(host, path).is_none(), "{host}{path}");
    }
}
