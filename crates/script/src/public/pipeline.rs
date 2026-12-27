//! Compiled synthetic HTTP input only. Neither the test transport nor
//! its process owner is linked into the one-shot worker.
use super::{
    handoff::{Destination, Offer, Pending},
    render,
    wire::View,
};
use resources::Url;
use resources::broker::{Broker, DocumentId, Intent};
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

#[path = "child.rs"]
mod child;

const PAGE: &str = "<!doctype html><style>.active{background:red}</style><body>\
    <script>const x=document.body;\
    Promise.resolve().then(()=>x.className='active')</script>\
    <script>if(x.className!=='active')throw Error();\
    document.addEventListener('DOMContentLoaded',()=>setTimeout(()=>x.setAttribute('style','background:blue'),0))</script>";

// The expected color follows independent element and attribute restrictions.
const CASES: [(&str, [u8; 4]); 4] = [
    ("script-src 'unsafe-inline'", [0, 0, 255, 255]),
    ("style-src-elem 'none'", [0, 0, 255, 255]),
    ("style-src-attr 'none'", [255, 0, 0, 255]),
    (
        "default-src 'none';script-src-elem 'unsafe-inline'",
        [255; 4],
    ),
];

struct Page {
    broker: Broker,
    id: DocumentId,
    offer: Offer,
}

fn prepare(generation: u64, policy: &str) -> Option<(Destination, Page)> {
    prepare_body(generation, policy, PAGE, (120, 80))
}

fn prepare_body(
    generation: u64,
    policy: &str,
    body: &str,
    (width, height): (u16, u16),
) -> Option<(Destination, Page)> {
    let mut broker = Broker::public();
    let url = Url::parse("https://docs.example.org/fixture").unwrap();
    let request = broker.navigate(None, Intent::Live, url).unwrap();
    let (target, pending) =
        Pending::start(View::new(1, generation, width, height, 1).unwrap(), request);
    // Supply every byte and address directly. No resolver or socket.
    let ticket = broker.dispatch().unwrap().ticket;
    broker
        .pin(ticket, &["93.184.216.34".parse().unwrap()])
        .unwrap();
    let head = format!(
        "HTTP/1.1 200 Test\r\nContent-Type: text/html\r\nContent-Security-Policy: {policy}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    broker.push(ticket, head.as_bytes()).unwrap();
    broker.push(ticket, body.as_bytes()).unwrap();
    let offer = pending.finish(&mut broker, ticket)?;
    assert!(broker.dispatch().is_none());
    Some((
        target,
        Page {
            broker,
            id: request.document(),
            offer,
        },
    ))
}

fn check_pixels(pixels: Vec<u8>, expected: [u8; 4]) {
    assert_eq!(pixels.len(), 120 * 80 * 4);
    assert!(pixels.chunks_exact(4).all(|p| p == expected));
}

#[test]
fn supplied_responses_control_the_final_paint() {
    assert!(prepare(1, "script-src 'none'").is_none());
    for (index, (policy, expected)) in CASES.into_iter().enumerate() {
        let (target, Page { broker, offer, .. }) = prepare(index as u64 + 2, policy).unwrap();
        let binding = offer.binding();
        let mut opening = Vec::new();
        let awaiting = offer.send(&broker, &binding.ready(), &mut opening).unwrap();
        let mut output = Vec::new();
        render(binding, opening.as_slice(), &mut output).unwrap();
        let pending = awaiting.read(output.as_slice()).unwrap();
        // This in-memory check has no child. The process test below
        // requires the actual reaped status of the launched executable.
        let pixels = pending
            .release(&broker, target, ExitStatus::from_raw(0))
            .unwrap();
        check_pixels(pixels, expected);
    }
}

#[test]
fn only_a_confined_child_can_receive_an_opening() {
    use child::Point::*;
    if cfg!(target_os = "linux") {
        child::exercise(prepare(1, CASES[0].0).unwrap(), Refusal);
        return;
    }
    assert!(cfg!(target_os = "macos"));
    for (index, (policy, color)) in CASES.into_iter().enumerate() {
        child::exercise(prepare(index as u64 + 1, policy).unwrap(), Success(color));
    }
    child::exercise(prepare(5, CASES[0].0).unwrap(), BeforeSend);
    child::exercise(prepare(6, CASES[2].0).unwrap(), BeforeRelease);
    // Keep a complete script in the first chunk. The receiver still
    // owes the entire declared document and EOF before it can run.
    let padded = format!("{PAGE}{}", " ".repeat(8192));
    child::exercise(
        prepare_body(7, CASES[0].0, &padded, (120, 80)).unwrap(),
        DuringSend,
    );
    // A 4 MiB surface exceeds the study pipe's buffering. Stop after
    // the first 64 KiB while the writer still owes the rest.
    child::exercise(
        prepare_body(8, CASES[0].0, PAGE, (1024, 1024)).unwrap(),
        DuringReply,
    );
    child::exercise(prepare(9, CASES[3].0).unwrap(), Success([255; 4]));
}
