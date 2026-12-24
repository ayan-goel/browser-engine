//! The real child behind a confirming pool. Linux checks order and refusal.
//! Only macOS also holds the child, which its first test observes.
use broker::ipc::{Budget, Error, LeaseState};
use broker::pool::Pool;
use resources::Subresource;
use std::os::unix::process::ExitStatusExt;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};

const PAGE: &str = "https://fixture.test/color.html";
static CALLS: AtomicU32 = AtomicU32::new(0);
static CHILD: AtomicI32 = AtomicI32::new(0);
static LEFT: AtomicBool = AtomicBool::new(false);

extern "C" fn accept(pid: i32) -> bool {
    CALLS.fetch_add(1, Ordering::Relaxed);
    CHILD.store(pid, Ordering::Relaxed);
    pid > 0
}

extern "C" fn refuse(pid: i32) -> bool {
    !accept(pid)
}

extern "C" fn leave(pid: i32) -> bool {
    LEFT.store(true, Ordering::Release);
    accept(pid)
}

pub fn run() {
    let path = std::env::current_exe().unwrap();
    let stop = AtomicBool::new(false);

    let pool = Pool::confirmed(&path, accept).unwrap();
    let mut tab = pool.client(1).unwrap();
    tab.navigate(1, PAGE, &stop).unwrap();
    // One check per document. Later requests stay with the same process.
    tab.fetch(1, Subresource::Style, "color.css", &stop)
        .unwrap();
    assert_eq!(CALLS.load(Ordering::Relaxed), 1);
    tab.close().unwrap();
    let first = CHILD.load(Ordering::Relaxed);
    tab.navigate(2, PAGE, &stop).unwrap();
    assert_eq!(CALLS.load(Ordering::Relaxed), 2);
    assert_ne!(CHILD.load(Ordering::Relaxed), first);
    tab.close().unwrap();

    // A caller that leaves during the check starts nothing and costs only
    // its own document.
    let pool = Pool::confirmed(&path, leave).unwrap();
    let mut tab = pool.client(1).unwrap();
    let caller = |_| {
        if LEFT.swap(false, Ordering::AcqRel) {
            LeaseState::Stopped
        } else {
            LeaseState::Live
        }
    };
    let budget = Budget::leased_public(&stop, &caller);
    let left = tab.navigate_with(1, PAGE, budget);
    assert_eq!(left.err(), Some(Error::Cancelled));
    let terminal = tab.terminal(1).unwrap();
    assert_eq!(terminal.status.signal(), Some(libc::SIGKILL));
    assert!(tab.navigate(2, PAGE, &stop).is_ok());
    tab.close().unwrap();

    // A refused image ends admission for every tab of this pool.
    let pool = Pool::confirmed(&path, refuse).unwrap();
    let mut tab = pool.client(1).unwrap();
    assert_eq!(tab.navigate(1, PAGE, &stop).err(), Some(Error::Untrusted));
    assert!(!tab.occupied());
    let terminal = tab.terminal(1).unwrap();
    assert_eq!(terminal.status.signal(), Some(libc::SIGKILL));
    let calls = CALLS.load(Ordering::Relaxed);
    let mut other = pool.client(2).unwrap();
    for document in 1..=2 {
        assert_eq!(
            other.navigate(document, PAGE, &stop).err(),
            Some(Error::Untrusted)
        );
    }
    assert_eq!(CALLS.load(Ordering::Relaxed), calls);
}
