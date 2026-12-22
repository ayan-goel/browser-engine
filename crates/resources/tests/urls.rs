use resources::{Url, UrlError};

#[test]
fn reader_uses_the_exact_key_through_query() {
    let home = Url::parse("fixture://reader/index.html").unwrap();
    let guide = home.join("./guide.html").unwrap();
    assert_eq!(guide.document_key(), "fixture://reader/guide.html");
    let back = guide.join("index.html#navigation").unwrap();
    assert_eq!(back.fragment(), Some("navigation"));
    assert_eq!(back.document_key(), home.as_str());
    assert_eq!(home.join("#navigation").unwrap(), back);
    assert_ne!(home.join("?").unwrap().document_key(), home.as_str());
    assert_ne!(home.join("%2Findex.html").unwrap(), home);
    for input in [
        "//other/index.html",
        "fixture://reader:80/",
        "//guest@reader/",
    ] {
        assert!(home.join(input).is_err(), "{input}");
    }
}

#[test]
fn absolute_and_relative_references_use_the_same_origin_parser() {
    let base = Url::parse("HTTPS://Example.ORG:443/a/b?s#old").unwrap();
    assert_eq!(base.origin().to_string(), "https://example.org");
    assert_eq!(
        base.origin(),
        Url::parse("https://EXAMPLE.org").unwrap().origin()
    );
    assert_ne!(
        base.origin(),
        base.join("//example.org:8443/").unwrap().origin()
    );
    for (reference, expected) in [
        ("", "/a/b?s"),
        ("?", "/a/b?"),
        ("#", "/a/b?s#"),
        ("#new", "/a/b?s#new"),
        ("?q=/../?#new", "/a/b?q=/../?#new"),
        ("./", "/a/"),
        (".", "/a/"),
        ("../c", "/c"),
        ("../../../", "/"),
        ("./a:b", "/a/a:b"),
        ("/a//b", "/a//b"),
        ("../%2e/a/.%2E", "/"),
        ("/x/%2F/y", "/x/%2F/y"),
        ("//EXAMPLE.ORG:0443", "/"),
        ("https://example.org?x", "/?x"),
    ] {
        let result = base.join(reference).unwrap();
        assert_eq!(result.as_str(), format!("https://example.org{expected}"));
        assert_eq!(Url::parse(result.as_str()).unwrap(), result);
    }
    assert_eq!(
        base.join("//Other.org/a").unwrap().as_str(),
        "https://other.org/a"
    );
    assert_eq!(base.join("#").unwrap().fragment(), Some(""));
    assert_eq!(base.join("").unwrap().fragment(), None);
}

#[test]
fn only_address_entry_supplies_a_scheme() {
    assert_eq!(
        Url::parse_address("Example.org:443/path").unwrap().as_str(),
        "https://example.org/path"
    );
    assert_eq!(
        Url::parse_address("example.org").unwrap().as_str(),
        "https://example.org/"
    );
    assert!(Url::parse("example.org").is_err());
    assert!(Url::parse_address("http://example.org").is_err());
    assert!(Url::parse_address("javascript:123").is_err());
    assert!(Url::parse_address("two words").is_err());
    assert!(
        Url::parse("https://example.org")
            .unwrap()
            .join("data:text/plain,hi")
            .is_err()
    );
}

#[test]
fn refuse_ambiguous_authorities_and_invalid_reference_bytes() {
    let base = Url::parse("https://example.org").unwrap();
    assert_eq!(base.join("//@example.org"), Err(UrlError::Credentials));
    assert_eq!(
        base.join("http://example.org"),
        Err(UrlError::UnsupportedScheme)
    );
    for input in [
        "//",
        "///example.org",
        "//example.org:",
        "//example.org:-1",
        "//example.org:0",
        "//example.org:65536",
        "//example..org",
        "//.example.org",
        "//example.org.",
        "//-example.org",
        "//example-.org",
        "//exa_mple.org",
        "//exämple.org",
        "//example%2eorg",
        "//example.org\\@other.org",
        "//example.org\r\nX:0",
        "//[2606:4700::1]suffix",
        "//2606:4700::1",
        "//[1.1.1.1]",
        "https:/bad",
        "/%",
        "/%G0",
        "/x y",
        "/x\n",
        "/x\0",
        "/x\\y",
        "/#a#b",
    ] {
        assert!(base.join(input).is_err(), "{input:?}");
    }
    assert!(base.join(&format!("//{}.org", "a".repeat(64))).is_err());
}

#[test]
fn reject_local_names_and_noncanonical_numeric_hosts() {
    for host in [
        "localhost",
        "a.localhost",
        "intranet",
        "device.local",
        "router.home.arpa",
        "127.1",
        "2130706433",
        "0x7f000001",
        "0177.0.0.1",
        "1.2.3.0x01",
        "256.2.3.4",
        "127.0.0.1",
        "[::1]",
        "[::ffff:7f00:1]",
        "[fe80::1%25en0]",
    ] {
        assert!(Url::parse(&format!("https://{host}/")).is_err(), "{host}");
    }
    assert_eq!(
        Url::parse("https://[2606:4700:0:0:0:0:0:1]:443")
            .unwrap()
            .as_str(),
        "https://[2606:4700::1]/"
    );
}

#[test]
fn limits_apply_before_and_after_resolution() {
    let base = Url::parse("https://example.org/").unwrap();
    let room = 8192 - base.as_str().len();
    for size in [room - 1, room] {
        let url = base.join(&"a".repeat(size)).unwrap();
        assert_eq!(Url::parse(url.as_str()).unwrap(), url);
    }
    assert_eq!(base.join(&"a".repeat(room + 1)), Err(UrlError::TooLong));
    assert_eq!(base.join(&"./".repeat(4097)), Err(UrlError::TooLong));
}

#[test]
fn dns_and_port_boundaries() {
    for size in 62..=64 {
        let address = format!("https://{}.org", "a".repeat(size));
        assert_eq!(Url::parse(&address).is_ok(), size <= 63);
    }
    for size in 252..=254 {
        let host = format!(
            "{}{}",
            ("a".repeat(63) + ".").repeat(3),
            "b".repeat(size - 192)
        );
        assert_eq!(Url::parse_address(&host).is_ok(), size <= 253);
    }
    for port in [1, 65534, 65535] {
        let url = Url::parse_address(&format!("example.org:{port}")).unwrap();
        assert_eq!(url.origin().port(), Some(port));
    }
}
