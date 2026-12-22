use super::*;
use crate::site::{COLOR, GUIDE, HOME};

fn opted_in() -> Event<'static> {
    Event::SubmitWithProvider {
        mode: Mode::Normal,
        provider: "https://Search.test:443/find",
    }
}

fn decide(text: &str, event: Event<'_>) -> Result<Decision, Refusal> {
    classify(&Url::parse(GUIDE).unwrap(), text, event)
}

#[test]
fn editing_never_evaluates_a_destination_or_query() {
    for text in ["guide.html", "two words", "a.test", "\0", &"x".repeat(4097)] {
        assert!(matches!(
            decide(text, Event::Editing),
            Ok(Decision::Editing)
        ));
    }
}

#[test]
fn fixture_names_take_priority_and_fragments_use_the_committed_base() {
    for (input, expected) in [
        ("  index.html ", HOME),
        ("#part", "fixture://reader/guide.html#part"),
        ("./guide.html", GUIDE),
        ("../index.html", HOME),
        ("//reader/color.html", COLOR),
        ("FIXTURE://READER/color.html", COLOR),
        ("/a/%2e%2e/index.html", HOME),
        ("guide.html#top", "fixture://reader/guide.html#top"),
    ] {
        let Ok(Decision::Fixture(fixture)) = decide(input, opted_in()) else {
            panic!("Expected a fixture for {input}");
        };
        assert_eq!(fixture.url().as_str(), expected);
    }
    for input in [
        "fixture://reader/gone.html",
        "fixture://reader/color.css",
        "./pattern.jpg",
        "/missing.html",
        "guide.html?",
        "index.html?q=1",
        "?",
    ] {
        assert!(
            matches!(decide(input, opted_in()), Err(Refusal::UnknownFixture)),
            "{input}"
        );
    }
}

#[test]
fn bare_hosts_and_literals_preserve_their_own_authority() {
    for (input, expected) in [
        ("Example.org", "https://example.org/"),
        (
            " HTTPS://Example.org:0443/a?q#f ",
            "https://example.org/a?q#f",
        ),
        (
            "example.org:8443/../guide.html",
            "https://example.org:8443/guide.html",
        ),
        ("1.1.1.1/x", "https://1.1.1.1/x"),
        ("[2606:4700:0:0:0:0:0:1]:443", "https://[2606:4700::1]/"),
    ] {
        let Ok(Decision::Https(url)) = decide(input, opted_in()) else {
            panic!("Expected HTTPS for {input}");
        };
        assert_eq!(url.as_str(), expected);
    }
}

#[test]
fn no_search_fallback_for_ambiguous_blocked_or_malformed_input() {
    for input in [
        "",
        " ",
        "localhost",
        "intranet",
        "back",
        "2130706433",
        "127.1",
        "127.0.0.1",
        "[::1]",
        "a.local",
        "bad..host",
        "bad host.test",
        "https:/bad",
        "http://a.test",
        "file:///index.html",
        "javascript:two words",
        "data:text/plain,hello",
        "fixture://user@reader/guide.html",
        "https://user:pass@a.test",
        "user@a.test",
        "a.test:65536",
        "https://[",
        "a.test/%xx",
        "a.test\\foo",
        "//other/guide.html",
        "two\nwords",
        "two\0 words",
        "two\u{85} words",
        "two\u{202e} words",
        "two words?",
        "1 2",
        "a / b",
        "example.org two words",
    ] {
        assert!(
            matches!(
                decide(input, opted_in()),
                Err(Refusal::InvalidInput | Refusal::Address(_))
            ),
            "{input:?}"
        );
    }
    for input in ["a.test:00025", "https://1.1.1.1:22", "[2606:4700::1]:6000"] {
        assert!(matches!(
            decide(input, opted_in()),
            Err(Refusal::Address(RequestError::BlockedPort))
        ));
    }
}

#[test]
fn query_requires_fresh_ordinary_opt_in_and_never_enters_the_result() {
    for query in ["two words", "  café  42  "] {
        assert!(matches!(
            decide(query, Event::Submit),
            Err(Refusal::SearchDisabled)
        ));
        let Ok(Decision::Search { provider }) = decide(query, opted_in()) else {
            panic!("Expected offline search classification");
        };
        assert_eq!(provider.as_str(), "https://search.test/find");
        let private = Event::SubmitWithProvider {
            mode: Mode::Private,
            provider: "https://search.test/find",
        };
        assert!(matches!(
            decide(query, private),
            Err(Refusal::SearchDisabled)
        ));
        assert!(matches!(
            decide(query, Event::Submit),
            Err(Refusal::SearchDisabled)
        ));
    }
}

#[test]
fn provider_must_be_an_explicit_clean_https_endpoint() {
    for provider in [
        "",
        "search.test",
        "http://search.test",
        "fixture://reader/guide.html",
        "https://user@search.test",
        "https://127.0.0.1",
        "https://search.test:25",
        "https://search.test/?",
        "https://search.test/#",
        "https://search.test/%G0",
    ] {
        let event = Event::SubmitWithProvider {
            mode: Mode::Normal,
            provider,
        };
        assert!(
            matches!(decide("two words", event), Err(Refusal::InvalidProvider)),
            "{provider}"
        );
    }
}

#[test]
fn submission_limit_counts_raw_utf8_before_trimming() {
    for bytes in 4095..=4097 {
        let input = "café noir";
        let padded = format!("{input}{}", " ".repeat(bytes - input.len()));
        let result = decide(&padded, opted_in());
        if bytes <= 4096 {
            assert!(matches!(result, Ok(Decision::Search { .. })));
        } else {
            assert!(matches!(result, Err(Refusal::InvalidInput)));
        }
    }
}
