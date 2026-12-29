use super::*;

#[test]
fn public_cache_diagnostics_are_inert_and_cannot_extend_policy() {
    let headers = [
        "CF-RAY: 1234-LHR",
        "Cf-Cache-Status: HIT",
        "Cache-Status: edge; hit",
        "CDN-Cache-Control: max-age=3600",
        "Cloudflare-CDN-Cache-Control: public",
    ];
    for header in headers {
        let (mut broker, id) = open(header).unwrap();
        assert!(broker.dispatch().is_none());
        broker.enqueue(id, Image, "img").unwrap();
        answer(
            &mut broker,
            200,
            &format!("Content-Type: image/png\r\n{header}"),
        )
        .unwrap();
        assert!(broker.dispatch().is_none());
    }
    let all = headers.join("\r\n");
    let (mut broker, id) =
        open(&format!("{all}\r\nContent-Security-Policy: img-src 'none'")).unwrap();
    assert_eq!(
        broker.enqueue(id, Image, "blocked"),
        Err(BrokerError::Forbidden)
    );
    assert!(broker.dispatch().is_none());
    for field in [
        "CF-Unknown: value",
        "Cache-Status-Policy: allow",
        "Content-Disposition: attachment",
        "Content-Length: 1",
        "Location: /redirect",
        "Required-Policy: feature",
    ] {
        assert!(open(&format!("{all}\r\n{field}")).is_err());
    }
}
