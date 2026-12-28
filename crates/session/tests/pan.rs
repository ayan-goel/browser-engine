//! A pan changes the visible part of a committed page without network work.
mod support;
use protocol::Pan;
use session::{Band, Effect, Event, Ticket};
use support::{Host, painted};

fn pan(host: &mut Host, delta: i32) -> Vec<Effect> {
    let document = host.rules.page().unwrap();
    host.tab.handle(Event::Pan {
        document,
        delta,
        offset: 0,
    })
}

fn work(effects: Vec<Effect>, expected: u32) -> (Ticket, Band) {
    let [(ticket, band)] = effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Raster { ticket, band, .. } => Some((*ticket, *band)),
            Effect::Open { .. } | Effect::Fetch { .. } => panic!("a pan cannot fetch"),
            _ => None,
        })
        .collect::<Vec<_>>()[..]
    else {
        panic!("expected one raster")
    };
    assert_eq!(band.viewport.left(), Some(expected));
    (ticket, band)
}

fn reply(host: &mut Host, (ticket, band): (Ticket, Band), limit: u32) -> Vec<Effect> {
    let mut frame = painted(band);
    frame.pan = Some(Pan {
        requested: band.viewport.left().unwrap(),
        limit,
    });
    host.tab.handle(Event::Painted {
        ticket,
        result: Ok(frame),
    })
}

#[test]
fn only_the_last_position_can_change_pixels_or_set_the_limit() {
    let mut host = Host::new();
    host.load("/a");
    let first = work(pan(&mut host, 10), 10);
    assert!(pan(&mut host, 20).is_empty());
    let stale = reply(&mut host, first, 0);
    assert!(!stale.iter().any(|e| matches!(e, Effect::Show { .. })));
    let last = work(stale, 30);
    let ready = reply(&mut host, last, 25);
    assert!(ready.iter().any(|e| matches!(e, Effect::Show { .. })));
    assert!(pan(&mut host, 10).is_empty());
    let left = work(pan(&mut host, -1), 24);
    assert!(
        reply(&mut host, left, 26)
            .iter()
            .any(|e| matches!(e, Effect::Fail { .. }))
    );
}

#[test]
fn limits_survive_extreme_motion_and_changed_documents_drop_it() {
    let mut host = Host::new();
    host.load("/a");
    assert!(pan(&mut host, i32::MIN).is_empty());
    let work_right = work(pan(&mut host, i32::MAX), session::MAX_EXTENT);
    reply(&mut host, work_right, 40);
    let work_left = work(pan(&mut host, i32::MIN), 0);
    reply(&mut host, work_left, 40);
    let document = host.rules.page().unwrap();
    assert!(
        host.tab
            .handle(Event::Pan {
                document: document + 1,
                delta: 4,
                offset: 0
            })
            .is_empty()
    );
}
