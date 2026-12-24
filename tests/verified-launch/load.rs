//! Sixteen live documents on two origins with more waiting. Some loads stop
//! in the middle and recover while the others finish.
use super::*;
use std::sync::Barrier;
use std::sync::atomic::AtomicU32;

const OPEN: usize = 16;
const EXTRA: usize = 8;

#[derive(Default)]
struct Count {
    waiting: AtomicU32,
    waited: AtomicU32,
    complete: AtomicU32,
    stopped: AtomicU32,
    cpu: std::sync::atomic::AtomicU64,
    peak: std::sync::atomic::AtomicU64,
}

fn origin(n: usize) -> &'static str {
    [PAGE, "https://fixture.test:8443/color.html"][n % 2]
}

fn finish(count: &Count, tab: &mut Client<'_>, document: u64) {
    tab.close().unwrap();
    let end = tab.terminal(document).unwrap();
    assert!(end.cpu_micros <= 3_000_000 && end.peak_bytes <= 256 << 20);
    count.cpu.fetch_add(end.cpu_micros, Ordering::Relaxed);
    count.peak.fetch_max(end.peak_bytes, Ordering::Relaxed);
}

fn load(pool: &Pool, count: &Count, n: usize, opened: impl FnOnce()) {
    let mut tab = pool.client(n as u64 + 1).unwrap();
    let stop = AtomicBool::new(false);
    let page = tab.navigate(1, origin(n), &stop).unwrap();
    assert!(page.body == include_bytes!("../fixtures/color.html"));
    opened();
    if n % 4 == 1 {
        assert_eq!(fetch(&mut tab, 1, "held.png").err(), Some(Error::Cancelled));
        count.stopped.fetch_add(1, Ordering::Relaxed);
        finish(count, &mut tab, 1);
        tab.navigate(2, origin(n), &stop).unwrap();
    }
    let document = if n % 4 == 1 { 2 } else { 1 };
    for (role, name) in [
        (Subresource::Style, "color.css"),
        (Subresource::Image, "pattern.png"),
        (Subresource::Image, "pattern.jpg"),
    ] {
        tab.fetch(document, role, name, &stop).unwrap();
    }
    finish(count, &mut tab, document);
    count.complete.fetch_add(1, Ordering::Relaxed);
}

pub fn run(folder: &Path) {
    study_select(SEALED, 0);
    let pool = Pool::confirmed(&folder.join("Controlled"), confirm).unwrap();
    let count = Count::default();
    let (full, seen) = (Barrier::new(OPEN + EXTRA), Barrier::new(OPEN));
    std::thread::scope(|scope| {
        for n in 0..OPEN + EXTRA {
            let (pool, count, full, seen) = (&pool, &count, &full, &seen);
            scope.spawn(move || {
                if n >= OPEN {
                    // Ask only once every slot is taken.
                    full.wait();
                    count.waiting.fetch_add(1, Ordering::AcqRel);
                    return load(pool, count, n, || {
                        count.waited.fetch_add(1, Ordering::AcqRel);
                    });
                }
                load(pool, count, n, || {
                    full.wait();
                    until(|| count.waiting.load(Ordering::Acquire) == EXTRA as u32);
                    std::thread::sleep(Duration::from_millis(300));
                    // No extra document may open while sixteen are live.
                    assert_eq!(count.waited.load(Ordering::Acquire), 0);
                    seen.wait();
                });
            });
        }
    });
    let get = |value: &AtomicU32| value.load(Ordering::Relaxed);
    println!(
        "storm broker {} {} {} {} {}",
        get(&count.complete),
        get(&count.stopped),
        get(&count.waited),
        count.cpu.load(Ordering::Relaxed),
        count.peak.load(Ordering::Relaxed)
    );
}
