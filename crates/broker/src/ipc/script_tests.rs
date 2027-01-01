//! What the public child may fetch for the scripts of a page.
use super::contract::{Contract, TOTAL};
use super::wire::Id;
use super::{Error, serve_public};
use crate::Outcome;
use resources::Subresource::{self, Code, Data, Image, Script};
use resources::{MediaType, Url, page};

const PAGE: &str = "https://www.a.test/";

fn reply(media: &str, extra: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {media}\r\n{extra}Content-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

type Part = Result<(MediaType, String), Error>;

/// Load a page with these headers, then each part. Every request that left
/// the child is listed with what came back for it.
fn load(
    headers: &str,
    parts: &[(Subresource, &str)],
    answer: impl Fn(&str) -> Vec<u8>,
) -> (u8, Vec<Part>, Vec<String>) {
    let mut id = Id::first(Contract::Public, 7, 11).unwrap();
    let mut input = vec![];
    id.write_request(&mut input, None, PAGE).unwrap();
    let mut ids = vec![];
    for (kind, name) in parts {
        id = id.next().unwrap();
        id.write_request(&mut input, Some(*kind), name).unwrap();
        ids.push(id);
    }
    let (mut output, mut sent) = (vec![], vec![]);
    serve_public(7, 11, &input[..], &mut output, |broker, work, _| {
        let first = work.kind.is_none();
        let bytes = if first {
            reply("text/html", headers, "<p>")
        } else {
            answer(work.url.as_str())
        };
        if !first {
            sent.push(work.url.as_str().to_owned());
        }
        broker
            .pin(work.ticket, &["93.184.216.34".parse().unwrap()])
            .unwrap();
        let pushed = broker.push(work.ticket, &bytes);
        let result = pushed
            .and_then(|_| broker.finish(work.ticket))
            .map_err(Into::into);
        Outcome {
            result,
            other_timeouts: vec![],
        }
    })
    .unwrap();
    let origin = Url::parse(PAGE).unwrap();
    let mut replies = &output[..];
    let first = Id::first(Contract::Public, 7, 11).unwrap();
    let (_, flags) = first
        .read_receipt(&mut replies, None, TOTAL, origin.origin())
        .unwrap();
    let results = ids.iter().zip(parts).map(|(id, (kind, _))| {
        let part = id.read_reply(&mut replies, Some(*kind), TOTAL, origin.origin())?;
        Ok((part.media, String::from_utf8(part.body).unwrap()))
    });
    (flags, results.collect(), sent)
}

fn files(url: &str) -> Vec<u8> {
    if url.ends_with(".js") {
        reply("text/javascript", "", "1")
    } else {
        reply("application/json", "", "{}")
    }
}

#[test]
fn scripts_come_from_anywhere_the_page_names_and_requests_only_from_its_site() {
    let parts = [
        (Script, "https://cdn.test/a.js"),
        (Code, "https://cdn.test/b.js"),
        (Data, "https://b.test/c"),
        (Code, "https://static.a.test/d.js"),
        (Data, "/e?f=1"),
    ];
    let (flags, results, sent) = load("", &parts, files);
    assert_eq!(flags & page::INLINE, page::INLINE);
    let script = || Ok((MediaType::Script, "1".to_owned()));
    let data = Ok((MediaType::Json, "{}".to_owned()));
    let refused = || Err(Error::Policy);
    assert_eq!(results, [script(), refused(), refused(), script(), data]);
    // INVARIANT: A refused name never reaches a resolver or a server.
    let expected = [
        "https://cdn.test/a.js",
        "https://static.a.test/d.js",
        "https://www.a.test/e?f=1",
    ];
    assert_eq!(sent, expected);
}

#[test]
fn a_redirect_cannot_carry_a_request_off_the_site() {
    let moved = |url: &str| {
        if url.contains("/go") {
            b"HTTP/1.1 302 Found\r\nLocation: https://b.test/x.js\r\nContent-Length: 0\r\n\r\n"
                .to_vec()
        } else {
            files(url)
        }
    };
    let (_, results, sent) = load(
        "",
        &[(Data, "/go"), (Code, "/go.js"), (Script, "/go.js")],
        moved,
    );
    assert_eq!(results[..2], [Err(Error::Policy), Err(Error::Policy)]);
    assert!(results[2].is_ok());
    assert_eq!(sent.iter().filter(|url| url.contains("b.test")).count(), 1);
}

#[test]
fn the_page_s_policy_decides_about_inline_scripts_and_files() {
    for (policy, inline, [own, other, data]) in [
        ("script-src 'self'", false, [true, false, true]),
        (
            "default-src 'self'; script-src 'unsafe-inline' *",
            true,
            [true, true, true],
        ),
        (
            "script-src 'unsafe-inline' 'nonce-x' *",
            false,
            [true, true, true],
        ),
        (
            "script-src 'strict-dynamic' 'nonce-x' *",
            false,
            [false, false, true],
        ),
        ("connect-src 'none'", true, [true, true, false]),
        ("sandbox", false, [false, false, false]),
        (
            "sandbox allow-scripts allow-same-origin",
            true,
            [true, true, true],
        ),
        (
            "require-trusted-types-for 'script'",
            false,
            [false, false, false],
        ),
    ] {
        let header = format!("Content-Security-Policy: {policy}\r\n");
        let parts = [
            (Script, "/a.js"),
            (Script, "https://cdn.test/a.js"),
            (Data, "/d"),
        ];
        let (flags, results, _) = load(&header, &parts, files);
        assert_eq!(flags & page::INLINE != 0, inline, "{policy}");
        let passed = [own, other, data];
        assert_eq!(
            results.iter().map(Result::is_ok).collect::<Vec<_>>(),
            passed,
            "{policy}"
        );
    }
}

#[test]
fn only_a_script_type_runs_and_only_text_is_data() {
    let typed = |url: &str| match url.rsplit('/').next().unwrap() {
        "html" => reply("text/html", "", "<p>"),
        "plain" => reply("text/plain", "", "x"),
        "image" => reply("image/png", "", "x"),
        _ => b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\n\r\nx".to_vec(),
    };
    for (kind, allowed) in [(Script, &[][..]), (Code, &[]), (Data, &["html", "plain"])] {
        for name in ["html", "plain", "image", "none"] {
            let (_, results, _) = load("", &[(kind, &format!("/{name}"))], typed);
            assert_eq!(
                results[0].is_ok(),
                allowed.contains(&name),
                "{kind:?} {name}"
            );
        }
    }
    // The studies' own wire has never heard of any of this.
    let id = Id::first(Contract::Fixture, 7, 11).unwrap().next().unwrap();
    for kind in [Script, Code, Data] {
        assert!(id.write_request(vec![], Some(kind), "a.js").is_err());
    }
    assert!(id.write_request(vec![], Some(Image), "a.png").is_ok());
}
