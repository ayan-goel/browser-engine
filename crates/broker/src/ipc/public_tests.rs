//! Wire 3, the contract between the app's broker service and its child.
use super::contract::{Contract, TOTAL};
use super::wire::Id;
use super::{Error, Tab, serve, serve_public};
use crate::Outcome;
use resources::Subresource::{Image, Style};
use resources::Url;
use resources::broker::{Broker, BrokerError, Dispatch};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const PAGE: &str = "https://docs.example.org/read?v=3";
const HTML: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\n\r\nok";
const GIF: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: image/gif\r\nContent-Length: 6\r\n\r\nGIF89a";
const CSS: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/css\r\nContent-Length: 1\r\n\r\nx";

fn doc() -> Id {
    Id::first(Contract::Public, 7, 11).unwrap()
}

fn answer(broker: &mut Broker, work: &Dispatch, response: &[u8]) -> Outcome {
    broker
        .pin(work.ticket, &["93.184.216.34".parse().unwrap()])
        .unwrap();
    let pushed = broker.push(work.ticket, response);
    let result = pushed.and_then(|_| broker.finish(work.ticket));
    Outcome {
        result: result.map_err(Into::into),
        other_timeouts: vec![],
    }
}

fn failed(broker: &mut Broker, work: &Dispatch, error: crate::Error) -> Outcome {
    broker.transport_failed(work.ticket).unwrap();
    Outcome {
        result: Err(error),
        other_timeouts: vec![],
    }
}

#[test]
fn any_named_origin_loads_with_its_query_and_binds_later_references() {
    let sheet = doc().next().unwrap();
    let foreign = sheet.next().unwrap();
    let mut input = vec![];
    doc().write_request(&mut input, None, PAGE).unwrap();
    sheet
        .write_request(&mut input, Some(Style), "/a.css?v=9")
        .unwrap();
    foreign
        .write_request(&mut input, Some(Image), "https://example.org/x.png")
        .unwrap();
    let mut output = vec![];
    let mut seen = vec![];
    serve_public(7, 11, &input[..], &mut output, |broker, work, _| {
        seen.push(work.url.as_str().to_owned());
        let response = match work.kind {
            None => HTML,
            Some(Style) => CSS,
            Some(Image) => GIF,
        };
        answer(broker, &work, response)
    })
    .unwrap();
    assert_eq!(
        seen,
        [
            PAGE,
            "https://docs.example.org/a.css?v=9",
            "https://example.org/x.png"
        ]
    );
    let origin = Url::parse(PAGE).unwrap();
    let mut replies = &output[..];
    let page = doc()
        .read_reply(&mut replies, None, TOTAL, origin.origin())
        .unwrap();
    assert_eq!(
        (page.final_url.as_str(), &page.body[..]),
        (PAGE, &b"ok"[..])
    );
    let part = sheet
        .read_reply(&mut replies, Some(Style), TOTAL, origin.origin())
        .unwrap();
    assert_eq!(part.final_url.request_target(), "/a.css?v=9");
    // A part names no base, so it may come from another public host.
    let picture = foreign
        .read_reply(&mut replies, Some(Image), TOTAL, origin.origin())
        .unwrap();
    assert_eq!(picture.final_url.origin().host(), "example.org");
    // The host rejects a document from any other expected origin.
    let other = Url::parse("https://example.org/").unwrap();
    assert_eq!(
        doc()
            .read_reply(&output[..], None, TOTAL, other.origin())
            .err(),
        Some(Error::Malformed)
    );
}

#[test]
fn a_move_names_one_other_public_origin_and_nothing_else() {
    let origin = Url::parse(PAGE).unwrap();
    let mut input = vec![];
    doc().write_request(&mut input, None, PAGE).unwrap();
    let mut output = vec![];
    serve_public(7, 11, &input[..], &mut output, |broker, work, _| {
        let away = b"HTTP/1.1 302 Found\r\nLocation: http://other.test/a?b\r\n\r\n";
        answer(broker, &work, away)
    })
    .unwrap();
    let expected = Url::parse("https://other.test/a?b").unwrap();
    assert_eq!(
        doc()
            .read_reply(&output[..], None, TOTAL, origin.origin())
            .err(),
        Some(Error::Moved(expected))
    );
    // A broken child cannot name its own origin, a private host or a part.
    for name in [
        PAGE,
        "https://10.0.0.1/",
        "https://93.184.216.34/",
        "http://a.test/",
    ] {
        let mut forged = doc().header(0x40 | 26, name.len()).to_vec();
        forged.extend(name.as_bytes());
        let result = doc().read_reply(&forged[..], None, TOTAL, origin.origin());
        assert_eq!(result.err(), Some(Error::Malformed), "{name}");
    }
    let sheet = doc().next().unwrap();
    let mut forged = sheet.header(0x80 | 26, 20).to_vec();
    forged.extend(b"https://other.test/a");
    let result = sheet.read_reply(&forged[..], Some(Style), TOTAL, origin.origin());
    assert_eq!(result.err(), Some(Error::Malformed));
}

#[test]
fn neither_version_reads_the_other_in_either_direction() {
    let fixture = Id::first(Contract::Fixture, 7, 11).unwrap();
    let url = "https://fixture.test/";
    for (writer, reader) in [(fixture, doc()), (doc(), fixture)] {
        let mut request = vec![];
        writer.write_request(&mut request, None, url).unwrap();
        assert_eq!(reader.read_request(&request[..]), Err(Error::Malformed));
        let mut output = vec![];
        let unused = |_: &mut Broker, _: Dispatch, _: &_| panic!("dispatched");
        let served = if reader.contract == Contract::Public {
            serve_public(7, 11, &request[..], &mut output, unused)
        } else {
            serve(7, 11, &request[..], &mut output, unused)
        };
        assert_eq!(served, Err(Error::Malformed));
        assert!(output.is_empty());
        let mut reply = vec![];
        writer
            .write_reply(&mut reply, None, Err(Error::Policy))
            .unwrap();
        let origin = Url::parse(url).unwrap();
        assert_eq!(
            reader
                .read_reply(&reply[..], None, TOTAL, origin.origin())
                .err(),
            Some(Error::Malformed)
        );
    }
}

#[test]
fn a_name_without_an_address_is_told_apart_only_for_the_document() {
    let dns = || crate::Error::Lookup(std::io::ErrorKind::NotFound);
    let origin = Url::parse(PAGE).unwrap();
    let image = doc().next().unwrap();
    for lost in [false, true] {
        let mut input = vec![];
        doc().write_request(&mut input, None, PAGE).unwrap();
        image
            .write_request(&mut input, Some(Image), "a.png")
            .unwrap();
        let mut output = vec![];
        serve_public(7, 11, &input[..], &mut output, |broker, work, _| {
            if lost || work.kind.is_some() {
                failed(broker, &work, dns())
            } else {
                answer(broker, &work, HTML)
            }
        })
        .unwrap();
        let mut replies = &output[..];
        let first = doc().read_reply(&mut replies, None, TOTAL, origin.origin());
        if lost {
            assert_eq!(first.err(), Some(Error::Dns));
            assert!(replies.is_empty());
        } else {
            // The document stays usable, so its owner must hear a local code.
            assert!(first.is_ok());
            assert_eq!(
                image
                    .read_reply(&mut replies, Some(Image), TOTAL, origin.origin())
                    .err(),
                Some(Error::Transport)
            );
        }
    }
    // The code is not a valid answer for a part or on wire 2.
    let part = image.header(0xc0 | 19, 0);
    let old = Id::first(Contract::Fixture, 7, 11)
        .unwrap()
        .header(0x40 | 19, 0);
    assert_eq!(
        image
            .read_reply(&part[..], Some(Image), TOTAL, origin.origin())
            .err(),
        Some(Error::Malformed)
    );
    assert_eq!(
        Id::first(Contract::Fixture, 7, 11)
            .unwrap()
            .read_reply(&old[..], None, TOTAL, origin.origin())
            .err(),
        Some(Error::Malformed)
    );
}

#[test]
fn a_malformed_dns_answer_is_a_dns_failure_only_on_the_new_wire() {
    let error = || crate::Error::Broker(BrokerError::Dns(resources::dns::Error::Mismatch));
    let url = "https://fixture.test/";
    let origin = Url::parse(url).unwrap();
    for (contract, code) in [
        (Contract::Fixture, Error::Protocol),
        (Contract::Public, Error::Dns),
    ] {
        let id = Id::first(contract, 7, 11).unwrap();
        let mut input = vec![];
        id.write_request(&mut input, None, url).unwrap();
        let mut output = vec![];
        let drive = |broker: &mut Broker, work: Dispatch, _: &_| failed(broker, &work, error());
        if contract == Contract::Public {
            serve_public(7, 11, &input[..], &mut output, drive).unwrap();
        } else {
            serve(7, 11, &input[..], &mut output, drive).unwrap();
        }
        assert_eq!(
            id.read_reply(&output[..], None, TOTAL, origin.origin())
                .err(),
            Some(code)
        );
    }
}

#[test]
fn the_host_refuses_a_destination_before_it_starts_a_child() {
    // A launch would fail with an I/O error instead of a policy refusal.
    let mut tab = Tab::under(Contract::Public, 7, Path::new("/nonexistent/child")).unwrap();
    let stop = AtomicBool::new(false);
    for (index, url) in [
        "http://example.org/",
        "https://127.0.0.1/",
        "https://93.184.216.34/",
        "https://[2606:4700::1111]/",
        "https://user@example.org/",
        "fixture://reader/",
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            tab.navigate(1 + index as u64, url, &stop).err(),
            Some(Error::Denied),
            "{url}"
        );
    }
    assert!(matches!(
        tab.navigate(20, PAGE, &stop).err(),
        Some(Error::Io(_))
    ));
}

#[test]
fn the_parent_waits_past_the_childs_own_deadlines_and_no_longer() {
    // S03 allows 30 s in total. A parent that gave up first would replace
    // the child's typed timeout with a kill and lose the reason.
    assert!(Contract::Public.exchange() > Duration::from_secs(30));
    assert_eq!(Contract::Public.exchange(), Duration::from_secs(35));
    assert_eq!(Contract::Fixture.exchange(), Duration::from_secs(5));
}
