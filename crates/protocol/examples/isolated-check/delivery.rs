//! The trusted parent exchanges bounded bytes but never interprets HTML.
use broker::{ipc::Error, pool::Pool};
use protocol::{Discovery, DiscoveryTab, Operation, Phase, RasterRequest, Resource};
use resources::{MediaType, Subresource};
use std::path::Path;
use std::sync::atomic::AtomicBool;

pub(super) fn fetch(worker: &Path, broker_path: &Path) -> RasterRequest {
    let pool = Pool::new(broker_path).unwrap();
    check_capacity(&pool);
    let mut broker = pool.tab().unwrap();
    let stop = AtomicBool::new(false);
    let doc = broker
        .navigate(2, "https://fixture.test/old/start#sample", &stop)
        .unwrap();
    assert_eq!(doc.media, MediaType::Html);
    assert!(matches!(
        broker.fetch(1, Subresource::Style, "color.css", &stop),
        Err(Error::Stale)
    ));
    assert!(matches!(
        broker.fetch(2, Subresource::Image, "https://other.test/a.png", &stop),
        Err(Error::Denied)
    ));

    let mut packet = RasterRequest {
        width: 1024,
        height: 1800,
        html: doc.body,
        resources: Default::default(),
    };
    let mut missing = 0;
    for (seq, phase) in [(1, Phase::Sheets), (2, Phase::Images)] {
        let mut scan = DiscoveryTab::new(broker.id(), worker).unwrap();
        let op = Operation::new(broker.id(), 2, seq).unwrap();
        let sheets = packet
            .resources
            .iter()
            .map(|(name, value)| {
                let Resource::Sheet(css) = value else {
                    panic!("image before discovery")
                };
                (name.clone(), Resource::Sheet(css.clone()))
            })
            .collect();
        scan.start(
            op,
            Discovery {
                phase,
                request: RasterRequest {
                    width: packet.width,
                    height: packet.height,
                    html: packet.html.clone(),
                    resources: sheets,
                },
            },
        )
        .unwrap();
        scan.finish(op).unwrap();
        let role = match phase {
            Phase::Sheets => Subresource::Style,
            Phase::Images => Subresource::Image,
        };
        for name in &scan.frame().unwrap().names {
            // Discovery is advisory. Only the broker knows the final base
            // after the redirect. An image failure must not lose the page.
            let delivery = match broker.fetch(2, role, name, &stop) {
                Ok(resource) => resource,
                Err(Error::Missing) if role == Subresource::Image => {
                    missing += 1;
                    continue;
                }
                Err(error) => panic!("unexpected broker outcome: {error:?}"),
            };
            let value = match (role, delivery.media) {
                (Subresource::Style, MediaType::Css) => {
                    Resource::Sheet(String::from_utf8(delivery.body).unwrap())
                }
                (Subresource::Image, MediaType::Png | MediaType::Jpeg | MediaType::Gif) => {
                    Resource::Image(delivery.body)
                }
                _ => panic!("wrong body type"),
            };
            assert!(packet.resources.insert(name.clone(), value).is_none());
        }
    }
    assert_eq!(missing, 1);
    assert_eq!(packet.resources.len(), 4);
    broker.close().unwrap();
    assert!(matches!(
        broker.fetch(2, Subresource::Style, "color.css", &stop),
        Err(Error::Stale)
    ));
    packet
}

fn check_capacity(pool: &Pool) {
    let url = "https://fixture.test/color.html";
    let go = AtomicBool::new(false);
    let mut clients: Vec<_> = (0..9).map(|_| pool.tab().unwrap()).collect();
    for client in &mut clients[..8] {
        assert_eq!(client.navigate(1, url, &go).unwrap().media, MediaType::Html);
    }
    // The ninth tab is refused without spawning. Only a new generation
    // can use the capacity released by the cancelled resource exchange.
    assert!(matches!(
        clients[8].navigate(1, url, &go),
        Err(Error::Limit)
    ));
    let stop = AtomicBool::new(true);
    assert!(matches!(
        clients[0].fetch(1, Subresource::Image, "pattern.png", &stop),
        Err(Error::Cancelled)
    ));
    assert!(matches!(
        clients[8].navigate(1, url, &go),
        Err(Error::Stale)
    ));
    assert_eq!(
        clients[8].navigate(2, url, &go).unwrap().media,
        MediaType::Html
    );
    println!("Eight concurrent broker children, refusal and slot recovery passed");
}
