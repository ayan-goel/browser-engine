//! What one page may weigh on wire 3, below, at and above each ceiling.
use super::budget_tests::decoded;
use super::contract::Contract;
use super::reply::Content;
use super::wire::Id;
use super::{Delivery, Error, MediaType, serve_public};
use crate::Outcome;
use resources::Subresource::{self, Image, Style};
use resources::broker::{Broker, Dispatch};
use resources::{Url, page};

const PAGE: &str = "https://docs.example.org/";

fn response(media: &str, size: usize) -> Vec<u8> {
    let mut bytes =
        format!("HTTP/1.1 200 OK\r\nContent-Type: {media}\r\nContent-Length: {size}\r\n\r\n")
            .into_bytes();
    let start = bytes.len();
    bytes.resize(start + size, b'x');
    // The signature alone makes a picture. Its decoder never runs here.
    if media == "image/png" {
        bytes[start..start + 8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    }
    bytes
}

/// Load a page and its parts. Return every reply the host accepted.
fn load(page: Vec<u8>, parts: &[(Subresource, Vec<u8>)]) -> Vec<Result<Delivery, Error>> {
    let first = Id::first(Contract::Public, 7, 11).unwrap();
    let mut input = vec![];
    first.write_request(&mut input, None, PAGE).unwrap();
    let mut id = first;
    for (role, _) in parts {
        id = id.next().unwrap();
        id.write_request(&mut input, Some(*role), "/part").unwrap();
    }
    let mut output = vec![];
    let mut responses = std::iter::once(&page).chain(parts.iter().map(|(_, bytes)| bytes));
    serve_public(7, 11, &input[..], &mut output, |broker, work, _| {
        answer(broker, &work, responses.next().unwrap())
    })
    .unwrap();
    let origin = Url::parse(PAGE).unwrap();
    let mut replies = &output[..];
    let mut remaining = Contract::Public.total();
    let mut results = vec![];
    let mut id = first;
    let mut roles = std::iter::once(None).chain(parts.iter().map(|(role, _)| Some(*role)));
    while !replies.is_empty() {
        let role = roles.next().unwrap();
        let result = id.read_reply(&mut replies, role, remaining, origin.origin());
        remaining -= result.as_ref().map_or(0, |part| part.body.len());
        results.push(result);
        id = id.next().unwrap();
    }
    results
}

fn answer(broker: &mut Broker, work: &Dispatch, response: &[u8]) -> Outcome {
    let peer = "93.184.216.34".parse().unwrap();
    broker.pin(work.ticket, &[peer]).unwrap();
    let pushed = broker.push(work.ticket, response);
    let result = pushed.and_then(|_| broker.finish(work.ticket));
    Outcome {
        result: result.map_err(Into::into),
        other_timeouts: vec![],
    }
}

#[test]
fn a_document_fits_the_renderer_or_fails_visibly() {
    for size in [page::HTML - 1, page::HTML, page::HTML + 1] {
        let results = load(response("text/html", size), &[]);
        assert_eq!(results.len(), 1);
        match &results[0] {
            Ok(part) => assert!(part.body.len() == size && size <= page::HTML),
            Err(error) => assert!(*error == Error::Limit && size > page::HTML),
        }
    }
}

#[test]
fn an_oversized_part_is_left_out_and_the_page_goes_on() {
    for size in [page::SHEET - 1, page::SHEET, page::SHEET + 1] {
        let results = load(
            response("text/html", 1),
            &[
                (Style, response("text/css", size)),
                (Image, response("image/png", 8)),
            ],
        );
        assert_eq!(results[1].is_ok(), size <= page::SHEET);
        if size > page::SHEET {
            assert_eq!(results[1].as_ref().err(), Some(&Error::Oversize));
        }
        assert!(results[2].is_ok());
    }
}

#[test]
fn the_page_total_counts_only_what_was_delivered() {
    // One response holds at most 8 MiB, less than a full page.
    let full = 8 << 20;
    let left = page::PACKET - page::HTML - full;
    let results = load(
        response("text/html", page::HTML),
        &[
            (Image, response("image/png", full)),
            (Image, response("image/png", left + 1)),
            (Image, response("image/png", left)),
            (Image, response("image/png", 8)),
        ],
    );
    assert!(results[0].is_ok() && results[1].is_ok());
    assert_eq!(results[2].as_ref().err(), Some(&Error::Oversize));
    assert_eq!(results[3].as_ref().unwrap().body.len(), left);
    assert_eq!(results[4].as_ref().err(), Some(&Error::Oversize));
}

#[test]
fn a_part_past_the_http_ceiling_is_also_left_out() {
    // The decoder stops this one long before the page budget sees it.
    let payload = decoded::zeros(decoded::DECODED + 1);
    let mut heavy = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Encoding: deflate\r\n\
         Content-Length: {}\r\n\r\n",
        payload.len()
    )
    .into_bytes();
    heavy.extend(payload);
    let results = load(
        response("text/html", 1),
        &[(Image, heavy), (Image, response("image/png", 8))],
    );
    assert_eq!(results[1].as_ref().err(), Some(&Error::Oversize));
    assert!(results[2].is_ok());
}

#[test]
fn a_child_that_sends_too_much_breaks_the_contract() {
    // The host never omits here. An honest child would have said so itself.
    let id = Id::first(Contract::Public, 7, 11).unwrap().next().unwrap();
    let mut reply = vec![];
    let url = Url::parse(PAGE).unwrap();
    id.write_reply(
        &mut reply,
        Some(Style),
        Ok(Content {
            style_blocks: 0,
            url: url.clone(),
            media: MediaType::Css,
            body: vec![0; page::SHEET + 1],
        }),
    )
    .unwrap();
    let result = id.read_reply(&reply[..], Some(Style), page::PACKET, url.origin());
    assert_eq!(result.err(), Some(Error::Limit));
    assert!(!Error::Limit.local() && Error::Oversize.local());
    // The code cannot excuse a document, which must fail as a whole.
    let first = Id::first(Contract::Public, 7, 11).unwrap();
    let bare = first.header(0x40 | 20, 0);
    let result = first.read_reply(&bare[..], None, page::PACKET, url.origin());
    assert_eq!(result.err(), Some(Error::Malformed));
}
