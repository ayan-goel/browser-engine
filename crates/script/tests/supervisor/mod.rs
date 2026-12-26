use child::Worker;
use std::path::Path;

mod child;
mod dom_actions;
mod limits;
mod reference;
mod session;
// The Mac test builds these same three files into its own host.
#[path = "../host/peer.rs"]
mod peer;
#[path = "../host/slot.rs"]
mod slot;
#[path = "../../src/wire.rs"]
mod wire;

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Code(i32),
    Killed,
}

pub fn run(worker: &Path, args: &[&str]) -> Outcome {
    Worker::start(worker, args).wait()
}

pub fn exercise(worker: &Path) {
    use Outcome::*;
    for (case, expected) in [
        ("stall", Killed),
        ("unknown", Code(2)),
        ("loop", Code(10)),
        ("microtask-loop", Code(10)),
        ("stack", Code(11)),
        ("task-time", Code(0)),
        ("stack-edges", Code(0)),
        ("heap-below", Code(0)),
        ("heap-minus-one", Code(12)),
        ("heap", Code(12)),
        ("heap-over", Code(12)),
        // The VM has no room for its own message here. The status must still
        // name the heap, and a script's bare null must not.
        ("heap-objects", Code(12)),
        ("throw-null", Code(3)),
        ("native-search", Killed),
        ("jobs", Code(13)),
        ("async-mixed", Code(13)),
        ("async-over", Code(13)),
        ("thenable-over", Code(13)),
        ("async-below", Code(0)),
        ("async-at", Code(0)),
        ("async-timer", Code(14)),
        ("slot-reuse", Code(0)),
        ("caught", Code(13)),
        ("rejected", Code(13)),
        ("intrinsics", Code(0)),
        ("chained", Code(13)),
        ("timers", Code(14)),
        ("reschedule", Code(14)),
        ("mixed", Code(13)),
        ("timers-below", Code(0)),
        ("timers-at", Code(0)),
        ("timer-order", Code(0)),
        ("below", Code(0)),
        ("at", Code(0)),
        ("no-io", Code(0)),
        ("surface", Code(0)),
        ("recovered", Code(0)),
        ("interaction", Code(0)),
        ("dom-lists", Code(0)),
        ("key-events", Code(0)),
        ("timer-turns", Code(0)),
        ("reading-queue", Code(0)),
        ("mdn-prevent-default", Code(0)),
        ("mdn-delegation", Code(0)),
        ("navigate", Code(0)),
        ("forms", Code(0)),
        ("form-mismatch", Code(15)),
        ("form-reopen", Code(0)),
        ("form-bounds", Code(0)),
        ("form-lines", Code(0)),
        ("fetch", Code(0)),
        ("denied", Code(0)),
    ] {
        assert_eq!(run(worker, &[case]), expected, "{case}");
        println!("{case} passed");
    }
    assert_eq!(run(worker, &["reading-queue", "extra"]), Code(2));
    assert_eq!(run(worker, &["session", "reading-queue"]), Code(2));
    assert_eq!(run(worker, &["timer-control"]), Code(0));
    Worker::start(worker, &["active-timer"]).navigate();
    assert_eq!(run(worker, &["replacement"]), Code(0));
    println!("timer control, cancellation and replacement passed");
    limits::check(worker);
    dom_actions::check(worker);
    session::check(worker);
}
