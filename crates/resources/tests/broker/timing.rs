use super::*;
use std::time::Duration;

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

#[test]
fn incomplete_headers_and_pending_pins_expire_only_after_ten_seconds() {
    // A manual monotonic clock makes exact boundaries independent of host load.
    let mut broker = Broker::default();
    let one = start(&mut broker, "a");
    let two = start(&mut broker, "b");
    let partial = dispatch(&mut broker);
    let pending = broker.dispatch().unwrap().ticket;
    broker.push(partial, &HTML[..HTML.len() - 1]).unwrap();
    for time in [9999, 10000] {
        assert!(broker.advance(ms(time)).unwrap().is_empty());
    }
    assert_eq!(broker.advance(ms(1)), Err(BrokerError::ClockReversed));
    let failures = broker.advance(ms(10001)).unwrap();
    assert_eq!(failures.len(), 2);
    for id in [one, two] {
        assert!(
            failures
                .iter()
                .any(|f| f.request == id && f.error == BrokerError::HeaderTimeout)
        );
    }
    assert_eq!(broker.push(partial, HTML), Err(BrokerError::Stale));
    assert_eq!(
        broker.pin(pending, &[ANSWER]).unwrap_err(),
        BrokerError::Stale
    );
}

#[test]
fn queueing_and_redirects_consume_the_same_total_deadline() {
    let mut broker = Broker::default();
    let id = start(&mut broker, "a");
    let queued = start(&mut broker, "b");
    let ticket = dispatch(&mut broker);
    broker.advance(ms(10000)).unwrap();
    broker.push(ticket, MOVED).unwrap();
    broker.finish(ticket).unwrap();
    broker.advance(ms(20000)).unwrap();
    let b = dispatch(&mut broker);
    let next = dispatch(&mut broker);
    assert_eq!(next.request(), id);
    assert_eq!(b.request(), queued);
    for time in [29999, 30000] {
        assert!(broker.advance(ms(time)).unwrap().is_empty());
    }
    broker.push(b, HTML).unwrap();
    broker.finish(b).unwrap();
    broker
        .push(next, b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\n\r\n")
        .unwrap();
    let failures = broker.advance(ms(30001)).unwrap();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].request, id);
    assert_eq!(failures[0].error, BrokerError::TotalTimeout);
    assert_eq!(broker.finish(next).unwrap_err(), BrokerError::Stale);
}

#[test]
fn stalled_bodies_and_queued_requests_expire_without_an_input_event() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    for _ in 0..9 {
        broker.enqueue(doc, Subresource::Image, "a").unwrap();
    }
    for _ in 0..8 {
        let ticket = dispatch(&mut broker);
        broker
            .push(ticket, b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\na")
            .unwrap();
    }
    assert!(broker.dispatch().is_none());
    assert!(broker.advance(ms(10001)).unwrap().is_empty());
    let failures = broker.advance(ms(30001)).unwrap();
    assert_eq!(failures.len(), 9);
    assert!(
        failures
            .iter()
            .all(|f| f.error == BrokerError::TotalTimeout)
    );
    assert!(broker.dispatch().is_none());
    broker.enqueue(doc, Subresource::Image, "new").unwrap();
    assert!(broker.dispatch().is_some());
}
