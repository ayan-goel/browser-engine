use super::*;

#[test]
fn per_origin_and_global_slots_return_after_cancellation() {
    let pool = Pool::new(Path::new("/controlled-broker")).unwrap();
    let a = Url::parse("https://a.test/").unwrap();
    let alias = Url::parse("https://A.test:443/other").unwrap();
    let b = Url::parse("https://b.test/").unwrap();
    let c = Url::parse("https://c.test/").unwrap();
    let mut slots = Vec::new();
    for _ in 0..8 {
        slots.push(pool.enter(a.origin()).unwrap());
    }
    assert!(matches!(pool.enter(alias.origin()), Err(Error::Limit)));
    for _ in 0..8 {
        slots.push(pool.enter(b.origin()).unwrap());
    }
    assert!(matches!(pool.enter(c.origin()), Err(Error::Limit)));
    drop(slots.pop());
    slots.push(pool.enter(c.origin()).unwrap());
    drop(slots);
    assert!(pool.enter(a.origin()).is_ok());
}

#[test]
fn concurrent_holders_cannot_race_the_origin_limit() {
    use std::sync::Barrier;
    let pool = Pool::new(Path::new("/controlled-broker")).unwrap();
    let gate = Barrier::new(32);
    let held = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..32)
            .map(|_| {
                scope.spawn(|| {
                    let url = Url::parse("https://fixture.test/color.html").unwrap();
                    let slot = pool.enter(url.origin());
                    gate.wait();
                    slot.is_ok()
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| usize::from(w.join().unwrap()))
            .sum::<usize>()
    });
    assert_eq!(held, 8);
    assert_eq!(pool.active.lock().unwrap().len(), 0);
}

#[test]
fn cancelled_and_invalid_launches_release_their_slots() {
    let pool = Pool::new(Path::new("/nonexistent-controlled-broker")).unwrap();
    let mut first = pool.tab().unwrap();
    let second = pool.tab().unwrap();
    assert_ne!(first.id(), second.id());
    for doc in 1..=10 {
        let stop = AtomicBool::new(doc % 2 == 0);
        assert!(
            first
                .navigate(doc, "https://fixture.test/color.html", &stop)
                .is_err()
        );
        assert!(pool.active.lock().unwrap().is_empty());
        assert!(matches!(
            first.fetch(doc, Subresource::Image, "x", &stop),
            Err(Error::Stale)
        ));
    }
}

#[test]
fn failed_reap_blocks_replacement_and_quarantines_on_drop() {
    use crate::ipc::Cleanup;
    use std::io::ErrorKind;
    let pool = Pool::new(Path::new("/controlled-broker")).unwrap();
    let url = Url::parse("https://fixture.test/color.html").unwrap();
    let mut tab = pool.tab().unwrap();
    let mut held: Vec<_> = (0..7).map(|_| pool.enter(url.origin()).unwrap()).collect();
    tab.current = Some((1, pool.enter(url.origin()).unwrap()));
    tab.last = 1;
    // A lost wait right must block replacement and remain charged after
    // the client vanishes, even as other slots of the same origin turn over.
    tab.channel.pending = Some(Process::scripted([Err(ErrorKind::PermissionDenied.into())]));
    assert_eq!(
        tab.close(),
        Err(Error::Cleanup {
            operation: None,
            failure: Cleanup::Wait(ErrorKind::PermissionDenied),
        })
    );
    let stop = AtomicBool::new(false);
    assert_eq!(
        tab.navigate(2, url.as_str(), &stop).err(),
        Some(Error::Cleanup {
            operation: None,
            failure: Cleanup::LostChild,
        })
    );
    assert_eq!(
        tab.navigate(2, url.as_str(), &stop).err(),
        Some(Error::Stale)
    );
    assert!(matches!(pool.enter(url.origin()), Err(Error::Limit)));
    drop(tab);
    assert!(matches!(pool.enter(url.origin()), Err(Error::Limit)));
    drop(held.pop());
    held.push(pool.enter(url.origin()).unwrap());
    assert!(matches!(pool.enter(url.origin()), Err(Error::Limit)));
    drop(held);
    let active = pool.active.lock().unwrap();
    assert_eq!(active.len(), 1);
    assert!(active[0].quarantine.is_some());
}

#[test]
fn confirmed_abnormal_wait_releases_capacity_only_once() {
    use crate::ipc::Cleanup;
    use std::os::unix::process::ExitStatusExt;
    let pool = Pool::new(Path::new("/controlled-broker")).unwrap();
    let url = Url::parse("https://fixture.test/color.html").unwrap();
    let mut tab = pool.tab().unwrap();
    let _sibling = pool.enter(url.origin()).unwrap();
    tab.current = Some((1, pool.enter(url.origin()).unwrap()));
    let status = std::process::ExitStatus::from_raw(libc::SIGTERM);
    tab.channel.pending = Some(Process::scripted([Ok(Some(status))]));
    assert_eq!(
        tab.close(),
        Err(Error::Cleanup {
            operation: None,
            failure: Cleanup::UnexpectedExit(status),
        })
    );
    tab.close().unwrap();
    drop(tab);
    assert_eq!(pool.active.lock().unwrap().len(), 1);
}
