//! Transfers that begin early, with a synthetic driver in place of sockets.
use super::ahead::{Desk, serve_ahead};
use super::contract::{Contract, TOTAL};
use super::wire::{AHEAD, Id};
use super::{Error, Subresource};
use crate::Outcome;
use resources::Url;
use resources::broker::Dispatch;
use std::collections::VecDeque;
use std::io::{BufReader, Read, Write, pipe};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Barrier, Mutex};
use std::time::{Duration, Instant};

const PAGE: &str = "https://fixture.test/";

/// Answer with the last letter of the path, or as its name says.
fn reply(desk: &Desk, work: &Dispatch) -> Result<resources::broker::Completion, crate::Error> {
    let (kind, body) = match work.kind {
        None => ("text/html", "<p>"),
        Some(Subresource::Style) => ("text/css", "p{}"),
        Some(_) => ("image/gif", "GIF89a"),
    };
    let path = work.url.request_target().to_owned();
    let head = match path.as_str() {
        "/gone.gif" => "HTTP/1.1 404 Gone\r\nContent-Length: 0\r\n\r\n".to_owned(),
        "/moved.gif" => {
            "HTTP/1.1 302 Found\r\nLocation: /b.gif\r\nContent-Length: 0\r\n\r\n".into()
        }
        "/away.gif" => {
            "HTTP/1.1 302 Found\r\nLocation: https://10.0.0.1/\r\nContent-Length: 0\r\n\r\n".into()
        }
        path => {
            let body = format!("{body}{path}");
            let length = body.len();
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {length}\r\n\r\n{body}"
            )
        }
    };
    let ticket = work.ticket;
    desk.with(|broker| {
        broker.pin(ticket, &["93.184.216.34".parse().unwrap()])?;
        broker.push(ticket, head.as_bytes())?;
        Ok(broker.finish(ticket)?)
    })
}

fn done(result: Result<resources::broker::Completion, crate::Error>) -> Outcome {
    Outcome {
        result,
        other_timeouts: vec![],
    }
}

/// Ask for a page and then for each name, announcing the ones behind it.
fn load(
    names: &[&str],
    drive: impl Fn(&Desk, Dispatch, &Instant) -> Outcome + Sync,
) -> Vec<Result<String, Error>> {
    let origin = Url::parse(PAGE).unwrap().origin().clone();
    let (requests, mut ask) = pipe().unwrap();
    let (mut replies, answers) = pipe().unwrap();
    std::thread::scope(|threads| {
        threads.spawn(|| serve_ahead(1, 2, BufReader::new(requests), answers, &drive));
        let mut id = Id::first(Contract::Public, 1, 2).unwrap();
        id.write_request(&mut ask, None, PAGE).unwrap();
        id.read_reply(&mut replies, None, TOTAL, &origin).unwrap();
        let mut results = vec![];
        for at in 0..names.len() {
            id = id.next().unwrap();
            let role = Some(Subresource::Image);
            let end = names.len().min(at + 1 + AHEAD);
            id.write_request(&mut ask, role, &names[at..end].join("\n"))
                .unwrap();
            let part = id.read_reply(&mut replies, role, TOTAL, &origin);
            results.push(part.map(|part| String::from_utf8(part.body).unwrap()));
        }
        drop(ask);
        assert_eq!(replies.read(&mut [0]).unwrap(), 0);
        results
    })
}

#[test]
fn six_parts_run_at_once_and_arrive_in_the_order_of_their_requests() {
    let names: Vec<_> = (0..14).map(|n| format!("{n}.gif")).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
    // The first six can only finish together.
    let together = Barrier::new(1 + AHEAD);
    let results = load(&names, |desk, work, _| {
        if work.kind.is_some() {
            most.fetch_max(now.fetch_add(1, SeqCst) + 1, SeqCst);
            let number = work.url.request_target()[1..].split('.').next().unwrap();
            let number: u64 = number.parse().unwrap();
            if number <= AHEAD as u64 {
                together.wait();
            }
            // Later parts finish first.
            std::thread::sleep(Duration::from_millis(40 - 2 * number));
            now.fetch_sub(1, SeqCst);
        }
        done(reply(desk, &work))
    });
    let expected: Vec<_> = names.iter().map(|n| Ok(format!("GIF89a/{n}"))).collect();
    assert_eq!(results, expected);
    assert_eq!(most.load(SeqCst), 1 + AHEAD);
}

#[test]
fn each_part_is_sent_once_and_keeps_its_own_outcome() {
    let sent = Mutex::new(vec![]);
    let names = [
        "a.gif",
        "gone.gif",
        "moved.gif",
        "away.gif",
        "https://10.0.0.1/x",
        "c.gif",
    ];
    let results = load(&names, |desk, work, _| {
        sent.lock()
            .unwrap()
            .push(work.url.request_target().to_owned());
        done(reply(desk, &work))
    });
    assert_eq!(
        results,
        [
            Ok("GIF89a/a.gif".into()),
            Err(Error::Missing),
            Ok("GIF89a/b.gif".into()),
            Err(Error::Policy),
            Err(Error::Policy),
            Ok("GIF89a/c.gif".into()),
        ]
    );
    let mut sent = sent.into_inner().unwrap();
    sent.sort();
    // Nothing went to the refused addresses.
    let once = [
        "/",
        "/a.gif",
        "/away.gif",
        "/b.gif",
        "/c.gif",
        "/gone.gif",
        "/moved.gif",
    ];
    assert_eq!(sent, once);
}

#[test]
fn one_stalled_part_times_out_alone() {
    // The clock retires the slow one after five seconds. Its own driver only
    // sees that it is gone, and that vaguer report must not count.
    let results = load(&["a.gif", "slow.gif", "b.gif"], |desk, work, _| {
        if work.url.request_target() == "/slow.gif" {
            while desk.with(|broker| broker.remaining(work.ticket)).is_ok() {
                std::thread::sleep(Duration::from_millis(5));
            }
            return done(Err(crate::Error::Cancelled));
        }
        done(reply(desk, &work))
    });
    assert!(results[0].is_ok() && results[2].is_ok());
    assert_eq!(results[1], Err(Error::Timeout));
}

#[test]
fn a_page_that_ends_stops_what_began_early() {
    let stopped = AtomicUsize::new(0);
    let (requests, mut ask) = pipe().unwrap();
    let mut id = Id::first(Contract::Public, 1, 2).unwrap();
    let mut input = vec![];
    id.write_request(&mut input, None, PAGE).unwrap();
    id = id.next().unwrap();
    id.write_request(&mut input, Some(Subresource::Image), "a.gif\nheld.gif")
        .unwrap();
    ask.write_all(&input).unwrap();
    drop(ask);
    serve_ahead(1, 2, BufReader::new(requests), vec![], |desk, work, _| {
        if work.url.request_target() == "/held.gif" {
            while !desk.over() {
                std::thread::sleep(Duration::from_millis(1));
            }
            stopped.fetch_add(1, SeqCst);
            return done(Err(crate::Error::Cancelled));
        }
        done(reply(desk, &work))
    })
    .unwrap();
    assert!(stopped.load(SeqCst) <= 1);
}

#[test]
fn only_a_public_part_may_announce_others_and_only_a_few() {
    let many = ["a.gif"; 2 + AHEAD].join("\n");
    let public = Id::first(Contract::Public, 1, 2).unwrap();
    let fixture = Id::first(Contract::Fixture, 1, 2).unwrap();
    let image = Some(Subresource::Image);
    let mut tried: VecDeque<_> = [
        (public, None, format!("{PAGE}\n{PAGE}")),
        (public.next().unwrap(), image, many),
        (fixture.next().unwrap(), image, "a.gif\nb.gif".into()),
    ]
    .into();
    while let Some((id, kind, text)) = tried.pop_front() {
        let mut bytes = vec![];
        assert_eq!(
            id.write_request(&mut bytes, kind, &text),
            Err(Error::Malformed)
        );
        let tag = if kind.is_none() { 1 } else { 3 };
        bytes.extend(id.header(tag, text.len()));
        bytes.extend(text.as_bytes());
        assert_eq!(id.read_request(&bytes[..]), Err(Error::Malformed));
    }
    let long = "x".repeat(2049);
    let id = public.next().unwrap();
    for text in [
        long.clone(),
        "\nb.gif".into(),
        format!("a\n{}", [&long[..]; 4].join("\n")),
    ] {
        assert_eq!(id.write_request(vec![], image, &text), Err(Error::Limit));
    }
}
