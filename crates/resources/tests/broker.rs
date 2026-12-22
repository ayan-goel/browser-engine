use std::net::{IpAddr, Ipv4Addr};

use resources::{
    HttpError, MediaType, RequestError, StaticError, Subresource, Url, UrlError,
    broker::{Broker, BrokerError, Completion, DocumentId, Intent, RequestId, Ticket},
};

#[path = "broker/coding.rs"]
mod coding;
#[path = "broker/response_policy.rs"]
mod response_policy;
#[path = "broker/scheduling.rs"]
mod scheduling;
#[path = "broker/static_page.rs"]
mod static_page;
#[path = "broker/timing.rs"]
mod timing;

const ANSWER: IpAddr = IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1));
const HTML: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 0\r\n\r\n";
const MOVED: &[u8] = b"HTTP/1.1 302 Moved\r\nLocation: /v2/home\r\nContent-Length: 0\r\n\r\n";

fn url(site: &str) -> Url {
    Url::parse(&format!("https://{site}.example.org/start#top")).unwrap()
}

fn start(broker: &mut Broker, site: &str) -> RequestId {
    broker
        .navigate(None, Intent::Controlled, url(site))
        .unwrap()
}

fn dispatch(broker: &mut Broker) -> Ticket {
    let ticket = broker.dispatch().unwrap().ticket;
    broker.pin(ticket, &[ANSWER]).unwrap();
    ticket
}

fn ready(broker: &mut Broker, site: &str) -> DocumentId {
    let id = start(broker, site);
    let ticket = dispatch(broker);
    assert_eq!(ticket.request(), id);
    assert!(broker.push(ticket, HTML).unwrap());
    assert!(matches!(broker.finish(ticket), Ok(Completion::Loaded(_))));
    id.document()
}

#[test]
fn denied_intent_and_invalid_destinations_cannot_create_work() {
    let mut broker = Broker::default();
    for intent in [Intent::Live, Intent::Submission, Intent::Callback] {
        assert_eq!(
            broker.navigate(None, intent, url("a")),
            Err(BrokerError::Denied)
        );
    }
    let fixture = Url::parse("fixture://reader/").unwrap();
    assert_eq!(
        broker.navigate(None, Intent::Controlled, fixture),
        Err(BrokerError::Request(RequestError::NotHttps))
    );
    assert!(broker.dispatch().is_none());
    let id = start(&mut broker, "a");
    let doc = id.document();
    assert_eq!(
        broker.enqueue(doc, Subresource::Style, "a"),
        Err(BrokerError::NotReady)
    );
    let ticket = broker.dispatch().unwrap().ticket;
    assert_eq!(broker.push(ticket, HTML), Err(BrokerError::NotPinned));
    assert_eq!(broker.finish(ticket).unwrap_err(), BrokerError::NotPinned);
    broker.pin(ticket, &[ANSWER]).unwrap();
    assert_eq!(
        broker.pin(ticket, &[ANSWER]).unwrap_err(),
        BrokerError::AlreadyPinned
    );
    broker.push(ticket, HTML).unwrap();
    broker.finish(ticket).unwrap();
    for reference in [
        "//b.example.org",
        "https://a.example.org:444/",
        "http://a.example.org",
    ] {
        assert!(matches!(
            broker.enqueue(doc, Subresource::Image, reference),
            Err(BrokerError::Request(_))
        ));
    }
    assert!(broker.dispatch().is_none());
}

#[test]
fn obsolete_or_foreign_completions_never_touch_a_new_document() {
    let mut broker = Broker::default();
    let old = start(&mut broker, "a");
    let first = dispatch(&mut broker);
    broker.push(first, HTML).unwrap();
    let new = broker
        .navigate(Some(old.document()), Intent::Controlled, url("b"))
        .unwrap();
    let second = dispatch(&mut broker);
    assert_ne!(new, old);
    assert_eq!(broker.close(old.document()), Err(BrokerError::Stale));
    assert_eq!(broker.push(first, HTML), Err(BrokerError::Stale));
    let mut other = Broker::default();
    start(&mut other, "b");
    let foreign = dispatch(&mut other);
    assert_eq!(broker.push(foreign, HTML), Err(BrokerError::Stale));
    broker.push(second, HTML).unwrap();
    broker.finish(second).unwrap();
    for ticket in [first, second] {
        assert_eq!(broker.finish(ticket).unwrap_err(), BrokerError::Stale);
    }
    broker
        .enqueue(new.document(), Subresource::Style, "a")
        .unwrap();
    broker.close(new.document()).unwrap();
    assert!(broker.dispatch().is_none());
}

#[test]
fn redirects_require_fresh_pins_and_reject_stale_hops() {
    let mut broker = Broker::default();
    let id = start(&mut broker, "a");
    let first = dispatch(&mut broker);
    broker.push(first, MOVED).unwrap();
    let Completion::Redirect(next) = broker.finish(first).unwrap() else {
        panic!()
    };
    assert_eq!(next.request_target(), "/v2/home");
    let second = broker.dispatch().unwrap().ticket;
    assert_ne!(second, first);
    assert_eq!(second.request(), id);
    assert_eq!(
        broker.pin(first, &[ANSWER]).unwrap_err(),
        BrokerError::Stale
    );
    assert_eq!(broker.push(first, HTML), Err(BrokerError::Stale));
    let answers = [ANSWER, IpAddr::V4(Ipv4Addr::LOCALHOST)];
    assert_eq!(
        broker.pin(second, &answers).unwrap_err(),
        BrokerError::Request(RequestError::Url(UrlError::ForbiddenAddress))
    );
    assert_eq!(broker.push(second, HTML), Err(BrokerError::Stale));
    assert!(broker.dispatch().is_none());
    assert_eq!(broker.close(id.document()), Err(BrokerError::Stale));
}

#[test]
fn a_sixth_redirect_or_an_origin_change_ends_the_request() {
    let mut broker = Broker::default();
    start(&mut broker, "a");
    for _ in 0..5 {
        let ticket = dispatch(&mut broker);
        broker.push(ticket, MOVED).unwrap();
        assert!(matches!(broker.finish(ticket), Ok(Completion::Redirect(_))));
    }
    let ticket = dispatch(&mut broker);
    broker.push(ticket, MOVED).unwrap();
    assert_eq!(
        broker.finish(ticket).unwrap_err(),
        BrokerError::Request(RequestError::RedirectLimit)
    );
    start(&mut broker, "a");
    let ticket = dispatch(&mut broker);
    broker
        .push(
            ticket,
            b"HTTP/1.1 301 Moved\r\nLocation: //b.example.org\r\nContent-Length: 0\r\n\r\n",
        )
        .unwrap();
    assert_eq!(
        broker.finish(ticket).unwrap_err(),
        BrokerError::Request(RequestError::OriginChange)
    );
    assert!(broker.dispatch().is_none());
}
