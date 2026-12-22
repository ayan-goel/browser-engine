//! The trusted parent exchanges bounded bytes but never interprets HTML.
use broker::{
    ipc::Error,
    pool::{Client, Pool},
};
use protocol::{DiscoveryTab, DocumentLoad, Operation, Phase, RasterFrame};
use resources::{MediaType, Subresource, Url};
use std::path::Path;
use std::sync::atomic::AtomicBool;

pub(super) fn fetch(worker: &Path, broker_path: &Path) -> RasterFrame {
    let pool = Pool::new(broker_path).unwrap();
    check_capacity(&pool);
    let mut broker = pool.tab().unwrap();
    let stop = AtomicBool::new(false);
    let target = Url::parse("https://fixture.test/old/start#sample").unwrap();
    let current = Operation::new(broker.id(), 2, 3).unwrap();
    let doc = broker.navigate(2, target.as_str(), &stop).unwrap();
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

    for id in [
        [broker.id() + 1, 2, 2],
        [broker.id(), 1, 2],
        [broker.id(), 2, 3],
    ] {
        assert_eq!(
            broker
                .fetch_next(id, Subresource::Style, "color.css", &stop)
                .err(),
            Some(Error::Stale)
        );
    }
    let page = DocumentLoad::start(broker.id(), 2, &target, 1024, 1800, doc).unwrap();
    let (page, attached, missing) = gather(worker, &mut broker, 2, page, &stop).unwrap();
    assert_eq!(missing, [("absent.png".into(), Error::Missing)]);
    assert_eq!(attached, 4);
    broker.close().unwrap();
    assert!(matches!(
        broker.fetch(2, Subresource::Style, "color.css", &stop),
        Err(Error::Stale)
    ));
    let ready = page.paint(worker).unwrap();
    let (address, frame) = ready.commit(current).unwrap();
    assert_eq!(address.as_str(), "https://fixture.test/color.html");
    frame
}

type Collected = (DocumentLoad, usize, Vec<(String, Error)>);

// Own the provisional page until both passes finish. A terminal failure
// drops the assembly and cannot leave the caller a drawable partial page.
pub(super) fn gather(
    worker: &Path,
    broker: &mut Client<'_>,
    document: u64,
    mut page: DocumentLoad,
    stop: &AtomicBool,
) -> Result<Collected, Error> {
    let mut missing = Vec::new();
    let mut attached = 0;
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
            let (id, expected) = page.expected().unwrap();
            assert_eq!(role, expected);
            match broker.fetch_next(id.ids(), role, &name, stop) {
                Ok(resource) => {
                    assert_eq!(
                        (resource.tab, resource.document, resource.role),
                        (broker.id(), document, Some(role))
                    );
                    page.attach(resource).unwrap();
                    attached += 1;
                }
                Err(error) if error.can_omit_resource() => {
                    missing.push((name, error));
                    page.missing(id, role).unwrap();
                }
                Err(error) => return Err(error),
            }
        }
    }
    Ok((page, attached, missing))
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
