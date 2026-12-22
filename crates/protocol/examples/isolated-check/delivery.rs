//! The trusted parent exchanges bounded bytes but never interprets HTML.
use broker::{ipc::Error, pool::Pool};
use protocol::{Assembly, DiscoveryTab, Phase, RasterRequest};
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
    assert_eq!(doc.final_url.as_str(), "https://fixture.test/color.html");
    assert_eq!(
        (doc.tab, doc.document, doc.sequence, doc.role),
        (broker.id(), 2, 1, None)
    );
    assert!(matches!(
        broker.fetch(1, Subresource::Style, "color.css", &stop),
        Err(Error::Stale)
    ));
    assert!(matches!(
        broker.fetch(2, Subresource::Image, "https://other.test/a.png", &stop),
        Err(Error::Denied)
    ));

    let mut page = Assembly::new(broker.id(), 2, 1024, 1800, doc.body).unwrap();
    let mut missing = 0;
    for phase in [Phase::Sheets, Phase::Images] {
        let mut scan = DiscoveryTab::new(broker.id(), worker).unwrap();
        let (op, request) = page.begin(phase).unwrap();
        scan.start(op, request).unwrap();
        scan.finish(op).unwrap();
        page.accept(op, scan.frame().unwrap().clone()).unwrap();
        let role = match phase {
            Phase::Sheets => Subresource::Style,
            Phase::Images => Subresource::Image,
        };
        while let Some(name) = page.next_name().map(str::to_owned) {
            match broker.fetch(2, role, &name, &stop) {
                Ok(resource) => {
                    assert_eq!(
                        (resource.tab, resource.document, resource.role),
                        (broker.id(), 2, Some(role))
                    );
                    assert_eq!(resource.final_url.origin(), doc.final_url.origin());
                    page.attach(&name, resource.media, resource.body).unwrap()
                }
                Err(Error::Missing) if role == Subresource::Image => {
                    missing += 1;
                    page.omit(&name).unwrap();
                }
                Err(error) => panic!("unexpected broker outcome: {error:?}"),
            }
        }
    }
    let packet = page.finish().unwrap();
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
