use broker::ipc::{Budget, Error, LeaseState, Tab};
use resources::Subresource::Image;
use std::cell::Cell;
use std::os::unix::process::ExitStatusExt;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

pub fn check() {
    let mut tab = Tab::new(7, &std::env::current_exe().unwrap()).unwrap();
    let stop = AtomicBool::new(false);
    let page = "https://fixture.test/color.html";
    for (document, expected) in [(1, Error::Cancelled), (2, Error::Timeout)] {
        tab.navigate(document, page, &stop).unwrap();
        assert!(tab.terminal(document).is_none());
        assert!(tab.terminal(document - 1).is_none());
        let observed = Cell::new(None);
        // Wait for the example's incomplete header. An empty pipe or a
        // simulated transport timeout cannot satisfy this checkpoint.
        let poll = |partial: bool| {
            if !partial {
                return LeaseState::Live;
            }
            if observed.get().is_none() {
                observed.set(Some(Instant::now()));
            }
            if document == 1 {
                LeaseState::Stopped
            } else {
                LeaseState::Expired
            }
        };
        let budget = Budget::leased(&stop, &poll);
        let reply = tab.fetch_with(document, Image, "held.png", budget);
        // Include return to the caller after the first blocked prefix.
        // The cleanup allowance is shorter than the child's five-second exit.
        let elapsed = observed.get().unwrap().elapsed();
        assert!(elapsed < Duration::from_millis(250), "{elapsed:?}");
        assert_eq!(reply.err(), Some(expected));
        let terminal = tab.terminal(document).unwrap();
        assert_eq!(terminal.status.signal(), Some(libc::SIGKILL));
        assert!(terminal.cpu_micros > 0 && terminal.peak_bytes > 0);
        assert!(tab.terminal(document + 1).is_none());
        tab.close().unwrap();
        assert_eq!(tab.terminal(document), Some(terminal));
        #[cfg(test)]
        eprintln!("held document {document} in {elapsed:?} {terminal:?}");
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
    assert!(tab.terminal(2).is_none());
    tab.close().unwrap();
    assert!(tab.terminal(3).is_some());
}
