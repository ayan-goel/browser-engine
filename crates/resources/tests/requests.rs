use std::net::IpAddr;

use resources::{Get, RequestError, Subresource, Url, UrlError};

fn address(value: &str) -> IpAddr {
    value.parse().unwrap()
}

fn document() -> Get {
    Get::document(Url::parse("https://EXAMPLE.org:443/docs/?id=2#private").unwrap()).unwrap()
}

#[test]
fn only_checked_https_generates_wire_bytes() {
    assert_eq!(
        Get::document(Url::parse("fixture://reader/index.html").unwrap()).unwrap_err(),
        RequestError::NotHttps
    );
    assert_eq!(document().pin(&[]).unwrap_err(), RequestError::NoAddresses);
    let mut answers = [address("1.1.1.1"), address("2606:4700:4700::1111")];
    let pinned = document().pin(&answers).unwrap();
    answers[0] = address("127.0.0.1");
    assert_eq!(pinned.peer().to_string(), "1.1.1.1:443");
    assert_eq!(pinned.request().url().fragment(), Some("private"));
    assert_eq!(pinned.serialize(), b"GET /docs/?id=2 HTTP/1.1\r\nHost: example.org\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n");
    assert!(document().pin(&answers).is_err());
}

#[test]
fn literal_addresses_are_their_own_pins() {
    let url = Url::parse("https://[2606:4700::1]:8443/a%20b?x=%23#y").unwrap();
    let pinned = Get::document(url.clone()).unwrap().pin(&[]).unwrap();
    assert_eq!(pinned.peer().to_string(), "[2606:4700::1]:8443");
    assert_eq!(pinned.serialize(), b"GET /a%20b?x=%23 HTTP/1.1\r\nHost: [2606:4700::1]:8443\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n");
    assert_eq!(
        Get::document(url)
            .unwrap()
            .pin(&[address("1.1.1.1")])
            .unwrap_err(),
        RequestError::LiteralMismatch
    );
    let literal = Get::document(Url::parse("https://8.8.8.8").unwrap()).unwrap();
    assert_eq!(literal.pin(&[]).unwrap().peer().ip(), address("8.8.8.8"));
}

#[test]
fn a_single_disallowed_answer_invalidates_the_entire_set() {
    for denied in [
        "0.0.0.0",
        "10.1.2.3",
        "100.64.0.0",
        "100.127.255.255",
        "127.9.8.7",
        "169.254.169.254",
        "172.16.0.0",
        "172.31.255.255",
        "192.0.0.9",
        "192.0.2.1",
        "192.88.99.1",
        "192.168.1.1",
        "198.18.0.1",
        "198.19.255.255",
        "198.51.100.1",
        "203.0.113.8",
        "224.0.0.1",
        "240.0.0.1",
        "255.255.255.255",
        "::",
        "::1",
        "::ffff:127.0.0.1",
        "64:ff9b::a00:1",
        "100::",
        "2001::1",
        "2001:db8::1",
        "2002:7f00:1::",
        "3fff:fff::",
        "fc00::1",
        "fd00::1",
        "fe80::1",
        "ff02::1",
    ] {
        let mixed = [address("1.1.1.1"), address(denied)];
        assert_eq!(
            document().pin(&mixed).unwrap_err(),
            RequestError::Url(UrlError::ForbiddenAddress),
            "{denied}"
        );
        assert_eq!(
            Url::parse(&format!(
                "https://{}/",
                if denied.contains(':') {
                    format!("[{denied}]")
                } else {
                    denied.to_owned()
                }
            )),
            Err(UrlError::ForbiddenAddress),
            "{denied}"
        );
    }
    for public in [
        "100.63.255.255",
        "100.128.0.0",
        "172.15.255.255",
        "172.32.0.0",
        "2606:4700::1",
    ] {
        assert!(document().pin(&[address(public)]).is_ok());
    }
}

#[test]
fn check_origin_before_resolution_and_recheck_after_redirect() {
    let pinned = document().pin(&[address("1.1.1.1")]).unwrap();
    for target in [
        "//other.org/",
        "https://example.org:444/",
        "fixture://reader/",
    ] {
        assert_eq!(
            pinned.request().redirect(target).unwrap_err(),
            RequestError::OriginChange
        );
        assert_eq!(
            pinned
                .request()
                .subresource(Subresource::Image, target)
                .unwrap_err(),
            RequestError::OriginChange
        );
    }
    let css = pinned
        .request()
        .subresource(Subresource::Style, "../screen.css")
        .unwrap();
    assert_eq!(css.url().as_str(), "https://example.org/screen.css");
    let next = css.redirect("//example.ORG:443/alt.css").unwrap();
    assert_eq!(next.kind(), Some(Subresource::Style));
    assert!(next.pin(&[address("127.0.0.1")]).is_err());
    assert!(
        pinned
            .request()
            .redirect("https://guest@example.org")
            .is_err()
    );
    assert!(pinned.request().redirect("http://example.org/").is_err());
}

#[test]
fn stop_after_five_redirects() {
    let mut current = document();
    for _ in 0..5 {
        current = current.redirect("./next").unwrap();
    }
    assert_eq!(
        current.redirect("/").unwrap_err(),
        RequestError::RedirectLimit
    );
}
