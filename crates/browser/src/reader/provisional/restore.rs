use super::*;
use engine::paint::{Painter, View};

fn frame(reader: &Reader, scroll: f64) -> Vec<u8> {
    let view = View {
        width: 320,
        height: 200,
        scale: 1.,
        scroll,
        focus: None,
    };
    Painter::new()
        .unwrap()
        .render(&reader.scene, reader.images(), view)
        .unwrap()
}

#[test]
fn direct_traversal_reuses_layout_but_never_reactivates_a_root() {
    let mut reader = open();
    let home = reader.document();
    reader.event("scroll", 57., 0., &measure);
    reader.event("open:color.html", 0., 0., &measure);
    let color = reader.document();
    reader.event("scroll", 450., 0., &measure);
    let pixels = frame(&reader, reader.snapshot().scroll);
    let never_measure = |_: &str, _: Font| panic!("repeated layout at identical width");
    reader.event("back", 0., 0., &never_measure);
    assert_eq!(reader.snapshot().url, HOME);
    assert_eq!(reader.snapshot().scroll, 57.);
    assert_ne!(reader.document(), home);
    let job = start(&mut reader, "forward");
    assert!(reader.begin(home, "stop", 0., 0., &measure).is_none());
    let ready = job.prepare(&never_measure).unwrap();
    assert!(reader.commit(ready, &never_measure));
    assert_ne!(reader.document(), color);
    assert_eq!(reader.snapshot().url, COLOR);
    assert_eq!(reader.snapshot().scroll, 450.);
    assert!(frame(&reader, reader.snapshot().scroll) == pixels);
    assert_eq!(reader.fixture_counts(), (3, 3));
    assert_eq!(reader.navigation_counts(), (3, 3));
    reader.begin(color, "renderer-failed", 0., 0., &measure);
    assert!(reader.snapshot().error.is_none());
}

#[test]
fn traversal_rechecks_width_and_preserves_fragment_scroll_across_zoom() {
    let mut reader = open();
    reader.event("open:color.html#folio", 0., 0., &measure);
    assert_eq!(reader.snapshot().scroll, 56.);
    reader.event("scroll", 45., 0., &measure);
    reader.event("open:guide.html", 0., 0., &measure);
    reader.event("resize", 800., 240., &measure);
    let job = start(&mut reader, "back");
    let ready = job.prepare(&measure).unwrap();
    reader.event("zoom-in", 0., 0., &measure);
    reader.event("next", 0., 0., &measure);
    assert!(reader.commit(ready, &measure));
    assert_eq!(reader.snapshot().focus, None);
    assert_eq!(reader.snapshot().zoom, 1.1);
    assert_eq!(reader.snapshot().scroll, 101.);
    assert_eq!(reader.snapshot().url, format!("{COLOR}#folio"));
    let mut oracle = open();
    oracle.event("resize", 800., 240., &measure);
    oracle.event("zoom-in", 0., 0., &measure);
    oracle.event("open:color.html", 0., 0., &measure);
    assert_eq!(reader.scene, oracle.scene);
    reader.event("resize", 320., 240., &measure);
    oracle.event("resize", 320., 240., &measure);
    assert_eq!(reader.scene, oracle.scene);
    reader.event("resize", 320., 10_000., &measure);
    reader.event("forward", 0., 0., &measure);
    reader.event("back", 0., 0., &measure);
    assert_eq!(reader.snapshot().scroll, 0.);
}

#[test]
fn ready_traversal_can_fail_stop_or_redirect_without_consuming_history_twice() {
    for command in ["back", "forward"] {
        for outcome in ["fail", "stop", "redirect"] {
            let mut reader = open();
            reader.event("open:color.html", 0., 0., &measure);
            if command == "forward" {
                reader.event("back", 0., 0., &measure);
            }
            let prior = reader.document();
            let job = start(&mut reader, command);
            let id = job.ticket();
            let late = job
                .prepare(&|_, _| panic!("expected saved layout"))
                .unwrap();
            let replacement = match outcome {
                "fail" => {
                    assert!(reader.fail(id, BrokerError::Transport));
                    let token = reader.snapshot().retry;
                    assert_ne!(token, 0);
                    start(&mut reader, &format!("retry:{token}"))
                }
                "stop" => {
                    reader.event("stop", 0., 0., &measure);
                    start(&mut reader, command)
                }
                _ => reader.dispatch(id, Some("index.html#navigation")).unwrap(),
            };
            assert!(!reader.commit(late, &measure));
            assert_eq!(reader.document(), prior);
            assert_eq!(reader.snapshot().can_back, command == "back");
            assert_eq!(reader.snapshot().can_forward, command == "forward");
            assert!(reader.commit(replacement.prepare(&measure).unwrap(), &measure));
            if outcome == "redirect" {
                assert!(reader.snapshot().url.ends_with("#navigation"));
                assert!(reader.snapshot().scroll > 0.);
            } else {
                assert_eq!(
                    reader.snapshot().url,
                    if command == "back" { HOME } else { COLOR }
                );
            }
            assert_eq!(reader.snapshot().can_back, command == "forward");
            assert_eq!(reader.snapshot().can_forward, command == "back");
        }
    }
}

#[test]
fn branching_drops_the_forward_key_and_its_saved_layout() {
    let mut reader = open();
    reader.event("open:color.html#folio", 0., 0., &measure);
    reader.event("back", 0., 0., &measure);
    assert!(reader.history_contains(COLOR));
    assert!(reader.previous.is_some());
    reader.event("open:#navigation", 0., 0., &measure);
    assert!(!reader.history_contains(COLOR));
    assert!(reader.previous.is_none());
    assert!(!reader.snapshot().can_forward);
}

#[test]
fn a_stopped_or_foreign_traversal_cannot_publish_or_repopulate_a_slot() {
    let mut first = open();
    let mut second = open();
    for reader in [&mut first, &mut second] {
        reader.event("open:color.html", 0., 0., &measure);
    }
    let foreign = start(&mut first, "back").prepare(&measure).unwrap();
    let waiting = start(&mut second, "back");
    assert!(!second.commit(foreign, &measure));
    assert_eq!(second.pending(), Some((waiting.ticket(), HOME)));
    second.event("stop", 0., 0., &measure);
    assert!(waiting.prepare(&measure).is_none());
    assert!(second.previous.is_none());
    assert_eq!(second.snapshot().url, COLOR);
    assert!(second.snapshot().can_back);
    assert_eq!(second.navigation_counts(), (1, 1));
}

#[test]
fn restored_image_bands_match_a_fresh_reader_with_the_bundled_fonts() {
    let metrics = Painter::new().unwrap();
    let measure = |text: &str, font| metrics.measure(text, font);
    let color = || {
        let mut reader = Reader::new().unwrap();
        reader.event("resize", 320., 200., &measure);
        reader.event("open:color.html", 0., 0., &measure);
        reader
    };
    let mut reader = color();
    reader.event("open:guide.html", 0., 0., &measure);
    reader.event("back", 0., 0., &|_, _| panic!("unexpected layout"));
    let fresh = color();
    assert_eq!(reader.scene, fresh.scene);
    let mut images = 0;
    for item in &fresh.scene.items {
        if let engine::layout::Paint::Image { index } = item.paint {
            let scroll = item.bounds.y;
            assert!(
                frame(&reader, scroll) == frame(&fresh, scroll),
                "image {index}"
            );
            images += 1;
        }
    }
    assert_eq!(images, 3);
}
