use broker::ipc::{Budget, Error, LeaseState, Tab};
use resources::Subresource::Image;
use std::cell::Cell;
use std::sync::atomic::AtomicBool;

pub fn check() {
    let mut tab = Tab::new(7, &std::env::current_exe().unwrap()).unwrap();
    let stop = AtomicBool::new(false);
    let page = "https://fixture.test/color.html";
    for (document, expected) in [(1, Error::Cancelled), (2, Error::Timeout)] {
        tab.navigate(document, page, &stop).unwrap();
        let observed = Cell::new(false);
        // Wait for the example's incomplete header. An empty pipe or a
        // simulated transport timeout cannot satisfy this checkpoint.
        let poll = |partial: bool| {
            if !partial {
                return LeaseState::Live;
            }
            observed.set(true);
            if document == 1 {
                LeaseState::Stopped
            } else {
                LeaseState::Expired
            }
        };
        let budget = Budget::leased(&stop, &poll);
        let reply = tab.fetch_with(document, Image, "held.png", budget);
        assert!(observed.get());
        assert_eq!(reply.err(), Some(expected));
        assert_eq!(
            tab.fetch(document, Image, "pattern.png", &stop).err(),
            Some(Error::Stale)
        );
        assert_eq!(
            tab.navigate(document, page, &stop).err(),
            Some(Error::Stale)
        );
    }
    let recovered = tab.navigate(3, page, &stop).unwrap();
    assert_eq!(
        recovered.body,
        include_bytes!("../../../../tests/fixtures/color.html")
    );
    tab.close().unwrap();
}
