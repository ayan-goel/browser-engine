use super::*;

#[test]
fn documents_precede_css_then_visible_images_with_fifo_ties() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    let image = broker.enqueue(doc, Subresource::Image, "i").unwrap();
    let first = broker.enqueue(doc, Subresource::Style, "s1").unwrap();
    let second = broker.enqueue(doc, Subresource::Style, "s2").unwrap();
    let root = start(&mut broker, "b");
    for expected in [root, first, second, image] {
        assert_eq!(dispatch(&mut broker).request(), expected);
    }
    assert!(broker.dispatch().is_none());
}

#[test]
fn skip_saturated_documents_and_origins_then_resume_after_cancellation() {
    let mut broker = Broker::default();
    let a = ready(&mut broker, "a");
    let same = ready(&mut broker, "a");
    let b = ready(&mut broker, "b");
    let c = ready(&mut broker, "c");
    let mut images = |doc, count| -> Vec<_> {
        (0..count)
            .map(|_| broker.enqueue(doc, Subresource::Image, "/").unwrap())
            .collect()
    };
    let left = images(a, 9);
    let shared = images(same, 1);
    let right = images(b, 8);
    let waiting = images(c, 1);
    for id in left[..8].iter().chain(&right) {
        assert_eq!(dispatch(&mut broker).request(), *id);
    }
    assert!(broker.dispatch().is_none());
    broker.cancel(right[0]).unwrap();
    assert_eq!(dispatch(&mut broker).request(), waiting[0]);
    broker.cancel(left[0]).unwrap();
    assert_eq!(dispatch(&mut broker).request(), left[8]);
    assert!(broker.dispatch().is_none());
    broker.close(a).unwrap();
    assert_eq!(dispatch(&mut broker).request(), shared[0]);
    assert!(broker.dispatch().is_none());
}

#[test]
fn queued_and_active_cancellation_leave_peers_usable() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    let old = broker.enqueue(doc, Subresource::Image, "a").unwrap();
    let queued = broker.enqueue(doc, Subresource::Image, "b").unwrap();
    let ticket = dispatch(&mut broker);
    broker.push(ticket, b"HTTP/1.1 ").unwrap();
    for id in [old, queued] {
        assert_eq!(broker.cancel(id), Ok(()));
        assert_eq!(broker.cancel(id), Err(BrokerError::Stale));
    }
    assert_eq!(broker.finish(ticket).unwrap_err(), BrokerError::Stale);
    assert!(broker.dispatch().is_none());
    broker.enqueue(doc, Subresource::Style, "b").unwrap();
    let ticket = dispatch(&mut broker);
    let failure = broker.transport_failed(ticket).unwrap();
    assert_eq!(failure.request, ticket.request());
    assert_eq!(failure.error, BrokerError::Transport);
    assert_eq!(
        broker.transport_failed(ticket).unwrap_err(),
        BrokerError::Stale
    );
    broker.enqueue(doc, Subresource::Style, "a").unwrap();
    let pending = broker.dispatch().unwrap();
    broker.close(doc).unwrap();
    assert_eq!(
        broker.pin(pending.ticket, &[ANSWER]).unwrap_err(),
        BrokerError::Stale
    );
}

#[test]
fn capacity_rejection_is_atomic_and_replacement_retires_queued_work() {
    let mut broker = Broker::default();
    let first = ready(&mut broker, "a");
    for _ in 1..64 {
        start(&mut broker, "a");
    }
    assert_eq!(
        broker.navigate(None, Intent::Controlled, url("b")),
        Err(BrokerError::Capacity)
    );
    for _ in 63..256 {
        broker.enqueue(first, Subresource::Style, "a").unwrap();
    }
    assert_eq!(
        broker.enqueue(first, Subresource::Style, "a"),
        Err(BrokerError::Capacity)
    );
    let new = broker
        .navigate(Some(first), Intent::Controlled, url("b"))
        .unwrap();
    assert_eq!(
        broker.enqueue(first, Subresource::Image, "a"),
        Err(BrokerError::Stale)
    );
    broker.cancel(new).unwrap();
    assert_eq!(broker.close(new.document()), Err(BrokerError::Stale));
    let mut full = Broker::default();
    let a = ready(&mut full, "a");
    let idle = ready(&mut full, "b");
    for _ in 0..256 {
        full.enqueue(a, Subresource::Image, "i").unwrap();
    }
    assert_eq!(
        full.navigate(Some(idle), Intent::Controlled, url("c")),
        Err(BrokerError::Capacity)
    );
    full.close(idle).unwrap();
}
