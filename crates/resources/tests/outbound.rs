use resources::{Url, outbound};

fn open(address: &str) -> String {
    outbound(Url::parse(address).unwrap()).as_str().into()
}

#[test]
fn a_wrapped_result_opens_its_own_destination() {
    for (wrapped, expected) in [
        (
            "uddg=https%3A%2F%2Fen.wikipedia.org%2Fwiki%2FRust_(programming_language)&rut=0a1b",
            "https://en.wikipedia.org/wiki/Rust_(programming_language)",
        ),
        (
            "rut=1&uddg=https%3A%2F%2Fa.test%2Fx%3Fq%3Dc%252B%252B%26p%3D2",
            "https://a.test/x?q=c%2B%2B&p=2",
        ),
        ("uddg=http%3A%2F%2Fa.test%2F", "https://a.test/"),
    ] {
        assert_eq!(
            open(&format!("https://duckduckgo.com/l/?{wrapped}")),
            expected
        );
    }
}

#[test]
fn every_other_link_stays_as_written() {
    for address in [
        "https://duckduckgo.com/l/?rut=1",
        "https://duckduckgo.com/l/?uddg=",
        "https://duckduckgo.com/l/?uddg=https%3A%2F%2Fa.test%2F%0A",
        "https://duckduckgo.com/l/?uddg=https%3A%2F%2Fa.test%2F%FF",
        "https://duckduckgo.com/l/?uddg=javascript%3A%2F%2Fa.test",
        "https://duckduckgo.com/l/?uddg=file%3A%2F%2F%2Fetc",
        "https://duckduckgo.com/l/?uddg=%2Frelative",
        "https://duckduckgo.com/l/?uddg=https%3A%2F%2Fduckduckgo.com%2Fl%2F%3Fuddg%3Dx",
        "https://duckduckgo.com/about?uddg=https%3A%2F%2Fa.test%2F",
        "https://links.duckduckgo.com/l/?uddg=https%3A%2F%2Fa.test%2F",
        "https://a.test/l/?uddg=https%3A%2F%2Fb.test%2F",
    ] {
        assert_eq!(open(address), address);
    }
}
