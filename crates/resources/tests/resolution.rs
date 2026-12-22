use resources::{
    Url,
    broker::{Broker, BrokerError, Intent, Ticket},
};
use std::time::Duration;

fn start() -> (Broker, Ticket) {
    let mut broker = Broker::default();
    broker
        .navigate(
            None,
            Intent::Controlled,
            Url::parse("https://fixture.test/path").unwrap(),
        )
        .unwrap();
    let ticket = broker.dispatch().unwrap().ticket;
    (broker, ticket)
}

fn answer(q: &[u8], addr: &[u8]) -> Vec<u8> {
    let mut result = q.to_vec();
    result[2..4].copy_from_slice(&[0x81, 0x80]);
    if !addr.is_empty() {
        result[7] = 1;
        result.extend([0xc0, 12]);
        result.extend_from_slice(&q[q.len() - 4..]);
        result.extend([0, 0, 0, 30, 0, addr.len() as u8]);
        result.extend_from_slice(addr);
    }
    result
}

#[test]
fn queued_dns_cannot_be_bypassed_or_reused_after_pin() {
    let (mut broker, t) = start();
    let q = broker.questions(t, 1, 2).unwrap();
    let a = answer(q.a(), &[1, 1, 1, 1]);
    let aaaa = answer(q.aaaa(), &[]);
    assert_eq!(
        broker.pin(t, &["8.8.8.8".parse().unwrap()]).unwrap_err(),
        BrokerError::Resolving
    );
    assert!(matches!(
        broker.questions(t, 3, 4),
        Err(BrokerError::Resolving)
    ));
    let plan = broker.resolve(t, &a, &aaaa).unwrap();
    assert_eq!(plan.peer().to_string(), "1.1.1.1:443");
    assert_eq!(
        broker.resolve(t, &a, &aaaa).unwrap_err(),
        BrokerError::AlreadyPinned
    );
    broker
        .push(
            t,
            b"HTTP/1.1 302 Found\r\nLocation: /new\r\nContent-Length: 0\r\n\r\n",
        )
        .unwrap();
    broker.finish(t).unwrap();
    let next = broker.dispatch().unwrap().ticket;
    assert_eq!(next.request(), t.request());
    assert_eq!(
        broker.resolve(t, &a, &aaaa).unwrap_err(),
        BrokerError::Stale
    );
    broker.questions(next, 3, 4).unwrap();
    assert!(matches!(
        broker.resolve(next, &a, &aaaa),
        Err(BrokerError::Dns(_))
    ));
    assert_eq!(broker.check_pinned(next), Err(BrokerError::Stale));
}

#[test]
fn closing_or_timing_out_drops_both_questions() {
    for timeout in [true, false] {
        let (mut broker, t) = start();
        let q = broker.questions(t, 1, 2).unwrap();
        let a = answer(q.a(), &[1, 1, 1, 1]);
        let aaaa = answer(q.aaaa(), &[]);
        if timeout {
            let failures = broker.advance(Duration::from_secs(11)).unwrap();
            assert_eq!(failures[0].error, BrokerError::HeaderTimeout);
        } else {
            broker.close(t.request().document()).unwrap();
        }
        assert_eq!(
            broker.resolve(t, &a, &aaaa).unwrap_err(),
            BrokerError::Stale
        );
    }
}

#[test]
fn denied_second_family_retires_both_before_tls() {
    let (mut broker, t) = start();
    let q = broker.questions(t, 1, 2).unwrap();
    let a = answer(q.a(), &[1, 1, 1, 1]);
    let aaaa = answer(q.aaaa(), &std::net::Ipv6Addr::LOCALHOST.octets());
    assert!(matches!(
        broker.resolve(t, &a, &aaaa),
        Err(BrokerError::Dns(_))
    ));
    assert_eq!(broker.check_pinned(t), Err(BrokerError::Stale));
}
