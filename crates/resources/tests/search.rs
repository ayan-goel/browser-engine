use resources::{Search, Url};

fn page() -> Url {
    Url::parse("https://docs.example.org/book/start?old=value#heading").unwrap()
}

#[test]
fn one_utf8_field_replaces_queries_without_accepting_extra_pairs() {
    for (action, expected) in [
        ("", "https://docs.example.org/book/start"),
        ("../find?old=ignored#here", "https://docs.example.org/find"),
        ("//index.example.org/", "https://index.example.org/"),
    ] {
        let search = Search::new(&page(), action, "q").unwrap();
        let target = search.destination("a +b=1&c?#%~*東京").unwrap();
        assert_eq!(
            target.as_str(),
            format!("{expected}?q=a+%2Bb%3D1%26c%3F%23%25%7E*%E6%9D%B1%E4%BA%AC")
        );
        assert_eq!(search.recipient(), target.origin().to_string());
        assert!(!format!("{target:?}").contains("a+"));
    }
}

#[test]
fn refuse_sensitive_fields_invalid_authorities_and_multiline_input() {
    for action in [
        "http://docs.example.org",
        "https://user@docs.example.org",
        "//8.8.8.8/",
        "//internal.local",
        "//example.org:22",
        "javascript:foo",
        "fixture://reader/",
    ] {
        assert!(Search::new(&page(), action, "q").is_none(), "{action}");
    }
    for name in [
        "",
        "password",
        "user",
        "login",
        "token",
        "creditcard",
        "q&b",
        "q=1",
        "q%00",
    ] {
        assert!(Search::new(&page(), "/find", name).is_none());
    }
    let search = Search::new(&page(), "/find", "query").unwrap();
    for value in ["", "   ", "a\rb", "a\nb", "a\0b", &"é".repeat(257)] {
        assert!(search.destination(value).is_none());
    }
    assert!(search.destination(&"é".repeat(256)).is_some());
}
