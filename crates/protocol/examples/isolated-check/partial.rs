//! Exercises the real serial broker and interpreted renderer with synthetic peers.
use broker::{ipc::Error, pool::Pool};
use protocol::{DocumentLoad, Operation, RasterRequest, RasterTab, Resource};
use resources::{Subresource, Url};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

pub(super) fn check(worker: &Path, path: &Path) {
    let pool = Pool::new(path).unwrap();
    check_attempts(&pool);
    let mut broker = pool.tab().unwrap();
    let stop = AtomicBool::new(false);
    for (id, name, error) in [
        (1, "stalled", Error::Timeout),
        (2, "cancelled", Error::Cancelled),
        (3, "broken", Error::Protocol),
    ] {
        let url = Url::parse(&format!("https://fixture.test/{name}")).unwrap();
        let doc = broker.navigate(id, url.as_str(), &stop).unwrap();
        let page = DocumentLoad::start(broker.id(), id, &url, 320, 240, doc).unwrap();
        assert_eq!(
            super::delivery::gather(worker, &mut broker, id, page, &stop).err(),
            Some(error)
        );
        assert_eq!(
            broker
                .fetch(id, Subresource::Image, "pattern.png", &stop)
                .err(),
            Some(Error::Stale)
        );
    }

    let url = Url::parse("https://fixture.test/partial").unwrap();
    let doc = broker.navigate(4, url.as_str(), &stop).unwrap();
    let html = doc.body.clone();
    let page = DocumentLoad::start(broker.id(), 4, &url, 320, 240, doc).unwrap();
    let (page, attached, missing) =
        super::delivery::gather(worker, &mut broker, 4, page, &stop).unwrap();
    broker.close().unwrap();
    assert_eq!(attached, 2);
    assert_eq!(
        missing,
        [
            ("pattern.gif".into(), Error::Policy),
            ("policy".into(), Error::Policy),
            ("status".into(), Error::HttpStatus(503)),
            ("wrong-cert".into(), Error::Certificate),
            ("transport".into(), Error::Transport),
            ("absent.png".into(), Error::Missing),
        ]
    );
    let id = Operation::new(broker.id(), 4, 3).unwrap();
    let (address, actual) = page.paint(worker).unwrap().commit(id).unwrap();
    assert_eq!(address, url);

    // Build the control independently of the discovered names and broker
    // replies. Only the successful sheet and PNG belong in this frame.
    let sheet = include_str!("../../../../tests/fixtures/color.css");
    let png = include_bytes!("../../../../tests/fixtures/pattern.png");
    let request = RasterRequest {
        width: 320,
        height: 240,
        html,
        resources: BTreeMap::from([
            ("color.css".into(), Resource::Sheet(sheet.into())),
            ("pattern.png".into(), Resource::Image(png.to_vec())),
        ]),
    };
    let mut reference = RasterTab::new(80, worker).unwrap();
    let control = Operation::new(80, 1, 1).unwrap();
    reference.start(control, request).unwrap();
    reference.finish(control).unwrap();
    assert!(
        actual
            .hits
            .iter()
            .any(|h| h.target.as_deref() == Some("guide.html"))
    );
    assert!(reference.frame() == Some(&actual));
    println!("Six local refusals, three terminal failures and exact recovery frame passed");
}

fn check_attempts(pool: &Pool) {
    let stop = AtomicBool::new(false);
    let mut tab = pool.tab().unwrap();
    tab.navigate(1, "https://fixture.test/color.html", &stop)
        .unwrap();
    let mut fetch = |seq, name: &str| {
        tab.fetch_next([tab.id(), 1, seq], Subresource::Image, name, &stop)
            .err()
            .unwrap()
    };
    let denied = fetch(2, "https://other.test/a.png");
    assert_eq!(denied, Error::Denied);
    assert!(!denied.can_omit_resource());
    // A local refusal spent an attempt but did not advance the pipe.
    for seq in 2..=128 {
        assert_eq!(fetch(seq, "absent.png"), Error::Missing);
    }
    assert_eq!(fetch(129, "pattern.png"), Error::Limit);
    assert_eq!(fetch(129, "pattern.png"), Error::Stale);
}
