//! Every short order of input and replies, from every stage of a load.
mod support;
use session::Event;
use support::{Host, LARGE, SMALL, size};

const CHOICES: usize = 19;

/// Three events cover every pair around a cancel in a debug build. The
/// service check raises this to four in an optimized one.
fn depth() -> u32 {
    std::env::var("SESSION_DEPTH").map_or(3, |depth| depth.parse().unwrap())
}

/// Bring a fresh tab to one stage. A full load takes six replies.
fn stage(index: usize) -> Host {
    let mut host = Host::new();
    let (paths, replies): (&[&str], usize) = match index {
        0..=6 => (&["/a"], index),
        7..=12 => (&["/a", "/b"], index - 6),
        _ => (&["/a", "/b", "/c"], 9),
    };
    let (last, earlier) = paths.split_last().unwrap();
    for path in earlier {
        host.load(path);
    }
    if index >= 13 {
        host.load(last);
        // Two entries lie behind and one ahead, scrolled across two bands.
        host.send(Event::Back);
        host.settle();
        let document = host.rules.page().unwrap();
        host.send(Event::Scroll {
            document,
            offset: 13,
        });
        host.settle();
        return host;
    }
    host.go(last);
    for _ in 0..replies {
        host.answer(true, 0, true);
    }
    host
}

const STAGES: usize = 14;

fn act(host: &mut Host, choice: usize) {
    let page = host.rules.page().unwrap_or(0);
    drop(match choice {
        0 => host.answer(true, 0, true),
        1 => host.answer(true, 0, false),
        2 => host.answer(true, 1, true),
        3 => host.answer(false, 0, true),
        4 => host.answer(false, 0, false),
        5 => host.repeat(),
        6 => host.go("/a"),
        7 => host.go("/b?q#part"),
        8 => host.go(":25/"),
        9 => host.send(Event::Stop),
        10 => host.send(Event::Back),
        11 => host.send(Event::Forward),
        12 => host.send(Event::Reload),
        13 => host.send(Event::Retry { offer: host.offer }),
        14 => host.send(Event::Close),
        15 => host.send(Event::Scroll {
            document: page,
            offset: 24,
        }),
        16 => host.send(Event::Resize(size(LARGE))),
        17 => host.send(Event::Resize(size(SMALL))),
        _ => {
            let operation = host.rules.frames().last().map_or(0, |(id, _)| *id);
            host.send(Event::Activate {
                document: page,
                operation,
                x: 15,
                y: 0,
            })
        }
    });
}

#[test]
fn every_short_order_keeps_the_rules() {
    // Only leaves need a replay, since each one checks its whole prefix.
    // Stages are independent, so they can share the available cores.
    let depth = depth();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        loop {
            let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if index >= STAGES {
                return;
            }
            for order in 0..CHOICES.pow(depth) {
                let mut host = stage(index);
                let mut rest = order;
                for _ in 0..depth {
                    act(&mut host, rest % CHOICES);
                    rest /= CHOICES;
                }
            }
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(work);
        }
    });
}

#[test]
fn long_walks_keep_the_rules_and_close_releases_everything() {
    // A fixed generator reaches depths the enumeration cannot, and any
    // failure repeats from the same seed.
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut commits = 0;
    for _ in 0..5_000 {
        let mut host = Host::new();
        for _ in 0..60 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            // Favor progress. Uniform choices rarely finish a load.
            let choice = (state >> 20) as usize % (CHOICES + 24);
            let choice = if choice >= CHOICES { 0 } else { choice };
            if choice != 14 {
                act(&mut host, choice);
            }
        }
        commits += usize::from(host.rules.page().is_some());
        host.send(Event::Close);
        assert!(
            host.waiting
                .iter()
                .all(|(t, _)| !host.rules.live(t.document))
        );
        while !host.waiting.is_empty() {
            assert!(host.answer(false, 0, true).is_empty());
        }
        assert!(host.go("/a").is_empty());
    }
    // Guard against a generator that stops finishing loads. A walk without
    // a page never exercises commits, bands or history.
    assert!(commits > 2_500, "only {commits} walks showed a page");
}
