mod support;
use session::{Band, Effect, Event, MAX_EXTENT, Reason};
use support::{Host, LARGE, SMALL, painted, size};

fn scroll(host: &mut Host, offset: u32) -> Vec<Effect> {
    let document = host.rules.page().unwrap();
    host.send(Event::Scroll { document, offset })
}

fn offsets(host: &Host) -> Vec<u32> {
    host.rules.frames().iter().map(|(_, b)| b.offset).collect()
}

fn rasters(effects: &[Effect]) -> Vec<u32> {
    let offset = |effect: &Effect| match effect {
        Effect::Raster { band, .. } => Some(band.offset),
        _ => None,
    };
    effects.iter().filter_map(offset).collect()
}

#[test]
fn scrolling_paints_missing_bands_and_releases_hidden_ones() {
    let mut host = Host::new();
    host.load("/a");
    assert_eq!(offsets(&host), [0]);
    assert_eq!(rasters(&scroll(&mut host, 4)), [10]);
    // The answer for band 10 is still useful at 12 but not at 24.
    assert!(rasters(&scroll(&mut host, 24)).is_empty());
    let effects = host.answer(true, 0, true);
    assert!(!effects.iter().any(|e| matches!(e, Effect::Show { .. })));
    assert_eq!(rasters(&effects), [20]);
    host.settle();
    assert_eq!(offsets(&host), [20, 30]);
    // The end of the page limits the view and needs no band beyond it.
    scroll(&mut host, u32::MAX);
    host.settle();
    assert_eq!(host.tab.handle(Event::Stop), []);
    let effects = host.send(Event::Reload);
    assert!(matches!(effects[0], Effect::Open { .. }));
    let effects = host.settle();
    let Some(Effect::Commit { view, frame, .. }) =
        effects.iter().find(|e| matches!(e, Effect::Commit { .. }))
    else {
        panic!("expected a commit")
    };
    assert_eq!((view.scroll, frame.band.offset), (25, 20));
}

#[test]
fn a_resize_keeps_old_frames_until_a_new_one_arrives() {
    let mut host = Host::new();
    host.load("/a");
    scroll(&mut host, 25);
    host.settle();
    let effects = host.send(Event::Resize(size(LARGE)));
    assert_eq!(effects.len(), 1);
    assert_eq!(rasters(&effects), [15]);
    // At this width the page is 25 tall, so the view moves up to 10.
    let effects = host.answer(true, 0, true);
    let Effect::Show { view, .. } = &effects[0] else {
        panic!("expected a frame")
    };
    assert_eq!((view.scroll, view.height), (10, 25));
    assert_eq!(rasters(&effects), [0]);
    host.settle();
    assert!(
        host.rules
            .frames()
            .iter()
            .all(|(_, b)| b.viewport == size(LARGE))
    );
}

#[test]
fn returning_to_a_size_before_its_frames_were_replaced_still_fills_the_view() {
    let mut host = Host::new();
    host.load("/a");
    host.send(Event::Resize(size(LARGE)));
    host.send(Event::Resize(size(SMALL)));
    host.settle();
    scroll(&mut host, 5);
    host.settle();
    assert_eq!(offsets(&host), [0, 10]);
}

#[test]
fn a_resize_during_the_first_raster_delays_the_commit() {
    let mut host = Host::new();
    host.go("/a");
    for _ in 0..5 {
        host.answer(true, 0, true);
    }
    assert!(host.send(Event::Resize(size(LARGE))).is_empty());
    let effects = host.answer(true, 0, true);
    assert_eq!((effects.len(), rasters(&effects)), (1, vec![0]));
    let effects = host.answer(true, 0, true);
    assert!(matches!(effects[0], Effect::Commit { .. }));
}

#[test]
fn a_failed_band_keeps_the_page_and_waits_for_reload() {
    let mut host = Host::new();
    host.load("/a");
    scroll(&mut host, 4);
    // One more try leaves the pictures out. The held frame stays meanwhile.
    let effects = host.answer(true, 0, false);
    assert_eq!(rasters(&effects), [0]);
    let [Effect::Raster { packet, .. }] = &effects[..] else {
        panic!("Expected one raster")
    };
    let kept = packet.request().resources.keys();
    assert_eq!(kept.collect::<Vec<_>>(), ["s.css"]);
    let effects = host.answer(true, 0, false);
    assert!(matches!(
        effects[..],
        [Effect::Fail {
            reason: Reason::Renderer,
            retry: None,
            ..
        }]
    ));
    assert_eq!(offsets(&host), [0]);
    assert!(rasters(&scroll(&mut host, 8)).is_empty());
    assert!(rasters(&host.send(Event::Resize(size(LARGE)))).is_empty());
    host.send(Event::Reload);
    host.settle();
    assert!(!offsets(&host).is_empty());
}

#[test]
fn a_renderer_cannot_change_the_extent_or_the_frame_size() {
    let band = |offset| Band {
        offset,
        viewport: size(SMALL),
    };
    for change in [
        (|p| p.content_height += 1) as fn(&mut session::Painted),
        |p| p.content_height = MAX_EXTENT + 1,
        |p| p.window.width -= 1,
        |p| p.window.offset += 1,
        |p| p.rgba.truncate(799),
    ] {
        let mut host = Host::new();
        host.load("/a");
        scroll(&mut host, 4);
        let ticket = host.waiting[0].0;
        let mut page = painted(band(10));
        change(&mut page);
        let effects = host.send(Event::Painted {
            ticket,
            result: Ok(page),
        });
        assert!(matches!(
            effects[..],
            [Effect::Fail {
                reason: Reason::Renderer,
                ..
            }]
        ));
    }
}

#[test]
fn a_reflow_cannot_relabel_the_document() {
    let mut host = Host::new();
    host.load("/a");
    host.send(Event::Resize(size(LARGE)));
    let (ticket, _) = host.waiting[0];
    let mut page = painted(Band {
        offset: 0,
        viewport: size(LARGE),
    });
    page.title = "A different document".into();
    let effects = host.send(Event::Painted {
        ticket,
        result: Ok(page),
    });
    assert!(matches!(
        effects[..],
        [Effect::Fail {
            reason: Reason::Renderer,
            ..
        }]
    ));
    assert_eq!(offsets(&host), [0]);
}

#[test]
fn a_scrolled_away_result_cannot_change_the_extent_or_halt_painting() {
    let mut host = Host::new();
    host.load("/a");
    scroll(&mut host, 4);
    scroll(&mut host, 24);
    let (ticket, _) = host.waiting.remove(0);
    let mut stale = painted(Band {
        offset: 10,
        viewport: size(SMALL),
    });
    stale.content_height += 1;
    let effects = host.send(Event::Painted {
        ticket,
        result: Ok(stale),
    });
    assert_eq!(rasters(&effects), [20]);
    host.settle();
    assert_eq!(offsets(&host), [20, 30]);
}

#[test]
fn a_load_is_not_delayed_by_drawing_the_old_page_for_its_notice() {
    let view = |height| Event::Resize(size((SMALL.0, height)));
    for ending in ["commit", "fail", "stop", "replace"] {
        let mut host = Host::new();
        host.load("/a");
        host.go("/b");
        // The notice takes a row, and the held frame still covers the rest.
        assert_eq!(rasters(&host.send(view(8))).len(), 0, "{ending}");
        match ending {
            "commit" => {
                host.settle();
                assert_eq!(
                    host.tab.address().unwrap().as_str(),
                    "https://fixture.test/b"
                );
            }
            "fail" => assert_eq!(rasters(&host.answer(true, 0, false)).len(), 1),
            "stop" => assert_eq!(rasters(&host.send(Event::Stop)).len(), 1),
            _ => {
                assert_eq!(rasters(&host.go("/c")).len(), 0);
                assert_eq!(rasters(&host.send(Event::Stop)).len(), 1);
            }
        }
        // A width or a taller view needs new frames even during a load.
        host.settle();
        host.go("/d");
        assert_eq!(
            rasters(&host.send(Event::Resize(size((SMALL.0 + 1, 8))))).len(),
            1,
            "{ending}"
        );
    }
}
