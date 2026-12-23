use super::navigation::prepare::Load;
use super::*;
use crate::site::{COLOR, GUIDE, HOME};
use ::resources::{StaticError, broker::BrokerError};
use std::sync::mpsc;

mod failures;
mod redirects;
mod restore;

fn measure(text: &str, font: Font) -> f64 {
    // Keep the layout oracle independent of installed fonts.
    text.chars().count() as f64 * font.size * 0.52
}

fn open() -> Reader {
    let mut reader = Reader::new().unwrap();
    reader.event("resize", 320., 200., &measure);
    reader
}

fn start(reader: &mut Reader, command: &str) -> Load {
    let id = reader
        .begin(reader.document(), command, 0., 0., &measure)
        .unwrap();
    let job = reader.dispatch(id, None).unwrap();
    assert!(reader.dispatch(id, None).is_none());
    job
}

#[test]
fn late_a_cannot_replace_b_or_add_a_second_history_entry() {
    let mut reader = open();
    let home = reader.document();
    let a = start(&mut reader, "open:guide.html");
    assert_eq!(reader.pending(), Some((a.ticket(), GUIDE)));
    let (entered, started) = mpsc::channel();
    std::thread::scope(|scope| {
        let (resume, paused) = mpsc::channel();
        // Hold A inside layout so B always commits before A finishes.
        let id = a.ticket();
        let late = scope.spawn(move || {
            let first = std::cell::Cell::new(true);
            a.prepare(&|text, font| {
                if first.replace(false) {
                    entered.send(()).unwrap();
                    paused.recv().unwrap();
                }
                measure(text, font)
            })
        });
        started.recv().unwrap();
        let b = start(&mut reader, "open:color.html");
        assert_eq!(reader.pending(), Some((b.ticket(), COLOR)));
        let result = b.prepare(&measure).unwrap();
        assert_eq!(reader.document(), home);
        assert_eq!(reader.snapshot().url, HOME);
        assert!(!reader.snapshot().can_back);
        assert!(!reader.cancel(id));
        assert!(!reader.fail(id, BrokerError::Transport));
        assert!(reader.commit(result, &measure));
        resume.send(()).unwrap();
        assert!(!reader.commit(late.join().unwrap().unwrap(), &measure));
    });
    assert_eq!(reader.pending(), None);
    assert_eq!(reader.snapshot().title, "The color of a pixel");
    assert_eq!(reader.snapshot().url, COLOR);
    assert!(reader.images().get(0).is_some());
    assert_eq!(reader.requests, 2);
    assert_eq!(reader.navigation_counts(), (2, 1));
    reader.event("back", 0., 0., &measure);
    assert_eq!(reader.snapshot().url, HOME);
    assert!(!reader.snapshot().can_back);
}

#[test]
fn stop_and_denied_replacement_retire_queued_and_ready_work() {
    for command in [
        "stop",
        "open:https://example.com",
        "open:example.org/../guide.html",
        "open:example.org:25",
        "open:two words",
        "open:guide.\nhtml",
    ] {
        let mut reader = open();
        reader.event("open:guide.html", 0., 0., &measure);
        reader.event("back", 0., 0., &measure);
        reader.event("scroll", 50., 0., &measure);
        let old = reader.document();
        let waiting = reader
            .begin(reader.document(), "forward", 0., 0., &measure)
            .unwrap();
        let queued = start(&mut reader, "forward");
        let ready = start(&mut reader, "forward").prepare(&measure).unwrap();
        let counts = reader.fixture_counts();
        reader.event(command, 0., 0., &measure);
        assert_eq!(reader.fixture_counts(), counts);
        assert_eq!(reader.pending(), None);
        assert!(reader.dispatch(waiting, None).is_none());
        assert!(queued.prepare(&measure).is_none());
        assert!(!reader.commit(ready, &measure));
        assert_eq!(reader.navigation_counts(), (3, 2));
        assert_eq!(reader.document(), old);
        assert_eq!(reader.snapshot().scroll, 50.);
        assert_eq!(reader.snapshot().error.is_some(), command != "stop");
        assert!(reader.snapshot().can_forward);
        reader.event("forward", 0., 0., &measure);
        assert_eq!(reader.snapshot().url, GUIDE);
    }
}

#[test]
fn closing_a_tab_retires_work_even_when_another_tab_requests_the_same_page() {
    let mut closed = open();
    let mut sibling = open();
    let a = start(&mut closed, "open:guide.html");
    let b = start(&mut sibling, "open:guide.html");
    let a_id = a.ticket();
    let result = a.prepare(&measure).unwrap();
    let queued = start(&mut closed, "reload");
    drop(closed);
    assert!(queued.prepare(&measure).is_none());
    assert!(!sibling.commit(result, &measure));
    assert!(!sibling.fail(a_id, BrokerError::Transport));
    assert_eq!(sibling.pending(), Some((b.ticket(), GUIDE)));
    assert!(sibling.commit(b.prepare(&measure).unwrap(), &measure));
    assert_eq!(sibling.snapshot().url, GUIDE);
}

#[test]
fn commit_uses_current_zoom_and_scroll_and_fragment_moves_keep_the_root() {
    let mut reader = open();
    let job = start(&mut reader, "open:color.html");
    let ready = job.prepare(&measure).unwrap();
    reader.event("resize", 810., 250., &measure);
    reader.event("zoom-in", 0., 0., &measure);
    reader.event("scroll", 40., 0., &measure);
    let old_scroll = reader.snapshot().scroll;
    assert!(reader.commit(ready, &measure));
    let mut reference = open();
    reference.event("resize", 810., 250., &measure);
    reference.event("zoom-in", 0., 0., &measure);
    reference.event("open:color.html", 0., 0., &measure);
    assert_eq!(reader.scene, reference.scene);
    let color = reader.document();
    reader.event("open:#folio", 0., 0., &measure);
    assert_eq!(reader.document(), color);
    assert_eq!(reader.navigation_counts(), (1, 2));
    reader.event("back", 0., 0., &measure);
    reader.event("back", 0., 0., &measure);
    assert_eq!(reader.snapshot().scroll, old_scroll);
}

#[test]
fn exhausted_generation_cannot_wrap_or_resurrect_a_job() {
    let mut reader = open();
    // Jump to the last two tickets without issuing billions of navigations.
    reader.generation = u64::MAX - 2;
    let first = start(&mut reader, "reload");
    let second = start(&mut reader, "reload");
    assert_ne!(first.ticket(), second.ticket());
    reader.event("reload", 0., 0., &measure);
    assert!(reader.snapshot().error.unwrap().contains("limit"));
    assert!(reader.pending().is_none());
    assert!(first.prepare(&measure).is_none() && second.prepare(&measure).is_none());
    assert_eq!(reader.navigation_counts(), (0, 0));
}

#[test]
fn queued_input_from_a_replaced_document_cannot_cancel_a_new_load() {
    let mut reader = open();
    let old = reader.document();
    reader.event("reload", 0., 0., &measure);
    let job = start(&mut reader, "open:guide.html");
    for action in ["stop", "open:color.html", "open:file:///a", "scroll"] {
        assert!(reader.begin(old, action, 100., 0., &measure).is_none());
        assert_eq!(reader.pending(), Some((job.ticket(), GUIDE)));
        assert_eq!(reader.snapshot().scroll, 0.);
        assert!(reader.snapshot().error.is_none());
    }
    assert!(reader.commit(job.prepare(&measure).unwrap(), &measure));
}
