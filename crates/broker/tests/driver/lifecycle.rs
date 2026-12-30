use super::{BrokerError, Completion, Error, Fault, Run};
use std::sync::atomic::Ordering;
use std::time::Duration;

#[test]
fn stop_cancels_before_io_and_after_blocking_operations() {
    let mut run = Run::new();
    run.io.stop.store(true, Ordering::Relaxed);
    assert_eq!(run.drive().result.unwrap_err(), Error::Cancelled);
    assert_eq!(run.io.resolver_calls, 0);
    run.assert_retired();

    let mut run = Run::new();
    run.io.fault = Fault::CancelDns;
    assert_eq!(run.drive().result.unwrap_err(), Error::Cancelled);
    assert_eq!(run.io.questions, [1]);
    assert!(run.io.connections.is_empty());
    run.assert_retired();

    for (fault, writes) in [
        (Fault::CancelConnect, 0),
        (Fault::CancelWrite, 1),
        (Fault::CancelRead, 1),
    ] {
        let mut run = Run::new();
        if fault == Fault::CancelWrite {
            run.io.stride = 1;
        }
        run.io.fault = fault;
        assert_eq!(run.drive().result.unwrap_err(), Error::Cancelled);
        assert_eq!(run.io.writes, writes);
        assert!(run.io.request.is_empty());
        assert!(run.io.stream_dropped);
        run.assert_retired();
    }

    // The stop arrives together with the last bytes of a whole message.
    let mut run = Run::new();
    run.io.fault = Fault::CancelAnswer;
    assert_eq!(run.drive().result.unwrap_err(), Error::Cancelled);
    run.assert_retired();
}

#[test]
fn deadlines_include_dns_and_report_sibling_expiry() {
    use resources::{Url, broker::Intent};

    for millis in [9999, 10000, 10001] {
        let mut run = Run::new();
        let url = Url::parse("https://other.test/").unwrap();
        let sibling = run.broker.navigate(None, Intent::Controlled, url).unwrap();
        run.broker.dispatch().unwrap();
        run.io.now.set(Duration::from_millis(millis));
        let outcome = run.drive();
        if millis <= 10000 {
            assert!(outcome.result.is_ok());
            assert!(outcome.other_timeouts.is_empty());
        } else {
            assert_eq!(
                outcome.result.unwrap_err(),
                Error::Broker(BrokerError::HeaderTimeout)
            );
            assert_eq!(outcome.other_timeouts.len(), 1);
            assert_eq!(outcome.other_timeouts[0].request, sibling);
            assert_eq!(run.io.resolver_calls, 0);
            run.assert_retired();
        }
    }
}

#[test]
fn redirect_requires_fresh_dispatch_and_answers() {
    let mut run = Run::new();
    run.io.response =
        b"HTTP/1.1 302 Found\r\nLocation: /next\r\nContent-Length: 0\r\n\r\n".to_vec();
    assert!(matches!(run.drive().result, Ok(Completion::Redirect(_))));
    let next = run.broker.dispatch().unwrap().ticket;
    assert_eq!(run.ticket.request(), next.request());
    assert_ne!(run.ticket, next);
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Broker(BrokerError::Stale)
    );
    assert_eq!(run.io.resolver_calls, 1);
    run.ticket = next;
    run.ids = [23, 44];
    run.io.v6 = std::net::Ipv6Addr::LOCALHOST.octets().to_vec();
    assert!(matches!(
        run.drive().result,
        Err(Error::Broker(BrokerError::Dns(_)))
    ));
    assert_eq!(run.io.questions, [1, 28, 1, 28]);
    assert_eq!(run.io.connections.len(), 1);
    run.assert_retired();
}

#[test]
fn duplicate_drive_cannot_cancel_an_existing_resolution_or_pin() {
    let mut run = Run::new();
    run.broker.questions(run.ticket, 1, 2).unwrap();
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Broker(BrokerError::Resolving)
    );
    assert!(matches!(
        run.broker.questions(run.ticket, 3, 4),
        Err(BrokerError::Resolving)
    ));

    let mut run = Run::new();
    run.broker
        .pin(run.ticket, &["93.184.216.34".parse().unwrap()])
        .unwrap();
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Broker(BrokerError::AlreadyPinned)
    );
    assert!(run.broker.check_pinned(run.ticket).is_ok());
}

#[test]
fn stale_hop_cannot_claim_the_new_hops_timeout() {
    let mut run = Run::new();
    run.io.response =
        b"HTTP/1.1 302 Found\r\nLocation: /next\r\nContent-Length: 0\r\n\r\n".to_vec();
    assert!(matches!(run.drive().result, Ok(Completion::Redirect(_))));
    let next = run.broker.dispatch().unwrap().ticket;
    run.io.now.set(Duration::from_secs(11));
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Broker(BrokerError::Stale)
    );
    run.ticket = next;
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Broker(BrokerError::HeaderTimeout)
    );
}

#[test]
fn per_operation_deadline_is_inclusive() {
    for millis in [999, 1000, 1001] {
        let mut run = Run::new();
        run.io.fault = Fault::Delay(Duration::from_millis(millis));
        let result = run.drive().result;
        if millis <= 1000 {
            assert!(result.is_ok());
        } else {
            assert_eq!(result.unwrap_err(), Error::Io(std::io::ErrorKind::TimedOut));
            assert!(run.io.connections.is_empty());
            run.assert_retired();
        }
    }
}

#[test]
fn queued_time_and_the_last_read_count_towards_the_total() {
    use resources::{Url, broker::Intent};

    for millis in [499, 500, 501] {
        let mut run = Run::new();
        let url = Url::parse("https://fixture.test/").unwrap();
        run.broker
            .navigate(
                Some(run.ticket.request().document()),
                Intent::Controlled,
                url,
            )
            .unwrap();
        assert!(
            run.broker
                .advance(Duration::from_secs(20))
                .unwrap()
                .is_empty()
        );
        run.ticket = run.broker.dispatch().unwrap().ticket;
        run.io.now.set(Duration::from_millis(29500));
        run.io.answer_delay = Duration::from_millis(millis);
        let result = run.drive().result;
        if millis <= 500 {
            assert!(result.is_ok());
        } else {
            assert_eq!(
                result.unwrap_err(),
                Error::Broker(BrokerError::TotalTimeout)
            );
            run.assert_retired();
        }
    }
}
