//! Exercise response checks and discovery in their actual controlled processes.
use broker::ipc::{Error, Tab};
use protocol::{DiscoveryTab, DocumentLoad, Operation, Phase};
use resources::Url;
use std::path::Path;
use std::sync::atomic::AtomicBool;

pub(super) fn check(worker: &Path, broker_path: &Path) {
    let mut broker = Tab::new(41, broker_path).unwrap();
    let stop = AtomicBool::new(false);
    for (id, url, error) in [
        (1, "https://fixture.test:25/", Error::Denied),
        (
            2,
            "https://fixture.test/unsupported-redirect",
            Error::Policy,
        ),
        (3, "https://fixture.test/utf16", Error::Policy),
    ] {
        assert_eq!(broker.navigate(id, url, &stop).err(), Some(error));
    }

    for (id, path) in [(4, "late-policy"), (5, "late-encoding"), (6, "protected")] {
        let url = Url::parse(&format!("https://fixture.test/{path}")).unwrap();
        let doc = broker.navigate(id, url.as_str(), &stop).unwrap();
        let mut load = DocumentLoad::start(41, id, &url, 320, 100, doc).unwrap();
        // Only the renderer can produce eligible names. Refused scans
        // must not make an earlier link available to the host.
        for phase in [Phase::Sheets, Phase::Images] {
            let (op, request) = load.begin(phase).unwrap();
            let mut scan = DiscoveryTab::new(41, worker).unwrap();
            scan.start(op, request).unwrap();
            let result = scan.finish(op);
            if path != "protected" {
                assert_eq!(result, Err(protocol::Error::WorkerExit));
                assert!(scan.frame().is_none());
                assert!(load.next_name().is_none());
                break;
            }
            result.unwrap();
            load.accept(op, scan.frame().unwrap().clone()).unwrap();
            assert!(load.next_name().is_none());
        }
        broker.close().unwrap();
        if path == "protected" {
            let ready = load.paint(worker).unwrap();
            let (address, frame) = ready.commit(Operation::new(41, id, 3).unwrap()).unwrap();
            assert_eq!(address, url);
            assert!(frame.rgba.as_chunks::<4>().0.iter().any(|p| *p != [255; 4]));
        } else {
            assert!(matches!(
                load.paint(worker),
                Err(protocol::Error::Unauthorized)
            ));
        }
    }
    println!("Static policy controls passed without dependent fetches");
}
