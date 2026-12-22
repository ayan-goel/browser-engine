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
