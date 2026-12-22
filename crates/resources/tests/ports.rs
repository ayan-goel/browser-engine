use resources::{
    Get, RequestError, Subresource, Url, UrlError,
    broker::{Broker, BrokerError, Intent},
};

// First column of WHATWG Fetch §2.9, retrieved 2026-12-22. Keep the
// literal list independent of any compressed ranges used by the planner.
const BLOCKED: &[u16] = &[
    0, 1, 7, 9, 11, 13, 15, 17, 19, 20, 21, 22, 23, 25, 37, 42, 43, 53, 69, 77, 79, 87, 95, 101,
    102, 103, 104, 109, 110, 111, 113, 115, 117, 119, 123, 135, 137, 139, 143, 161, 179, 389, 427,
    465, 512, 513, 514, 515, 526, 530, 531, 532, 540, 548, 554, 556, 563, 587, 601, 636, 989, 990,
    993, 995, 1719, 1720, 1723, 2049, 3659, 4045, 4190, 5060, 5061, 6000, 6566, 6665, 6666, 6667,
    6668, 6669, 6679, 6697, 10080,
];

#[test]
fn fetch_policy_matches_every_effective_port() {
    for port in 1..=u16::MAX {
        let url = Url::parse(&format!("https://fixture.test:{port}/")).unwrap();
        assert_eq!(
            Get::document(url).is_err(),
            BLOCKED.binary_search(&port).is_ok(),
            "port {port}"
        );
    }
    assert_eq!(
        Url::parse("https://fixture.test:0/"),
        Err(UrlError::InvalidPort)
    );
}

#[test]
fn a_blocked_replacement_leaves_no_work_and_preserves_the_current_ticket() {
    let mut broker = Broker::default();
    let current = Url::parse("https://fixture.test/read").unwrap();
    let request = broker
        .navigate(None, Intent::Controlled, current.clone())
        .unwrap();
    for &port in &BLOCKED[1..] {
        for host in ["fixture.test", "1.1.1.1", "[2606:4700:4700::1111]"] {
            let url = Url::parse(&format!("https://{host}:{port:05}/")).unwrap();
            assert_eq!(
                broker.navigate(Some(request.document()), Intent::Controlled, url),
                Err(BrokerError::Request(RequestError::BlockedPort))
            );
        }
    }
    let work = broker.dispatch().unwrap();
    assert_eq!(work.ticket.request(), request);
    assert!(broker.dispatch().is_none());
    let get = Get::document(current).unwrap();
    for reference in ["//fixture.test:25/a", "https://fixture.test:006000/b"] {
        assert_eq!(
            get.redirect(reference).unwrap_err(),
            RequestError::OriginChange
        );
        assert_eq!(
            get.subresource(Subresource::Style, reference).unwrap_err(),
            RequestError::OriginChange
        );
    }
}
