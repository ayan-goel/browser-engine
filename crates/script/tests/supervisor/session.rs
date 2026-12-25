use super::peer::{Event, Peer};
use super::reference;
use super::slot::Slot;
use super::wire::{Action, HEADER, Phase, Reply, Request};
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

mod catalog;

struct Tab {
    slot: Slot,
    peer: Peer,
    events: Receiver<Event>,
}

fn connect(worker: &Path, name: &str, document: u32) -> (Peer, Receiver<Event>) {
    let (send, events) = channel();
    let peer = Peer::start(worker, name, document, move |event| {
        let _ = send.send(event);
    });
    (peer, events)
}

fn next(events: &Receiver<Event>) -> Event {
    // One operation includes at most one 100 ms task and one small frame.
    events
        .recv_timeout(Duration::from_secs(2))
        .expect("missing reply")
}

impl Tab {
    fn open(worker: &Path, name: &str) -> Self {
        let mut slot = Slot::default();
        let request = slot.open();
        let (mut peer, events) = connect(worker, name, request.document);
        peer.send(request);
        let mut tab = Self { slot, peer, events };
        tab.settle_open();
        tab
    }

    /// Replace the document and return the old one, still alive.
    fn navigate(&mut self, worker: &Path, name: &str) -> (Peer, Receiver<Event>) {
        let request = self.slot.open();
        assert!(self.slot.frame().is_none());
        let (mut peer, events) = connect(worker, name, request.document);
        peer.send(request);
        let old = (
            std::mem::replace(&mut self.peer, peer),
            std::mem::replace(&mut self.events, events),
        );
        self.settle_open();
        old
    }

    fn settle_open(&mut self) {
        let opened = self.settle();
        assert!(opened.phase == Phase::Done && opened.ran && opened.painted);
        assert_eq!((opened.reads, opened.submissions), (0, 0));
    }

    fn settle(&mut self) -> Reply {
        let Event::Reply(reply, pixels) = next(&self.events) else {
            panic!("worker ended");
        };
        assert!(self.slot.deliver(reply, pixels));
        reply
    }

    fn run(&mut self, action: Action) -> Reply {
        let request = self.slot.issue(action).unwrap();
        self.peer.send(request);
        self.settle()
    }

    fn shows(&self, html: &str) {
        assert!(
            self.slot.frame() == Some(&reference::frame(&format!("<!doctype html>{html}"))[..]),
            "wrong frame"
        );
    }
}

const TRACE: &str = "<body style='margin:0'><p style='color:red'>";

pub fn check(worker: &Path) {
    catalog::check(worker);
    boundaries(worker);
    replacement(worker);
    for (name, stop) in [("busy", "running loop"), ("stalled", "native stall")] {
        interrupted(worker, name);
        println!("session replaced during a {stop}");
    }
    submissions(worker);
    refusals(worker);
    println!("session frames, late replies and submissions passed");
}

fn boundaries(worker: &Path) {
    let mut tab = Tab::open(worker, "event");
    tab.shows("<body style='margin:0'><button>Go</button><p>idle</p>");
    let input = tab.run(Action::Input);
    // One reply covers the listeners and their promise job. The three due
    // timers each need a separate turn, so no reply can merge two tasks.
    assert!(input.ran && input.painted && tab.slot.commits() == 2);
    tab.shows(&format!("{TRACE}CTUP</p><span>end</span>"));
    for text in ["CTUPAM", "CTUPAMB", "CTUPAMBL"] {
        assert!(tab.run(Action::Turn).painted);
        tab.shows(&format!("{TRACE}{text}</p><span>end</span>"));
    }
    let idle = tab.run(Action::Turn);
    assert!(!idle.ran && !idle.painted && tab.slot.commits() == 5);
    assert_eq!(tab.peer.close(), Some(0));
}

fn replacement(worker: &Path) {
    let mut tab = Tab::open(worker, "event");
    // Leave a complete, valid dirty frame from the old document unread.
    let request = tab.slot.issue(Action::Input).unwrap();
    tab.peer.send(request);
    let (mut old, events) = tab.navigate(worker, "event");
    let Event::Reply(reply, pixels) = next(&events) else {
        panic!("missing late frame");
    };
    assert!(reply.painted && reply.document + 1 == tab.slot.document());
    // Both documents use the same fixture and operation numbers. Only the
    // document number can tell this frame from a current one.
    let expected = tab.slot.issue(Action::Input).unwrap();
    assert!(!tab.slot.deliver(reply, pixels));
    tab.shows("<body style='margin:0'><button>Go</button><p>idle</p>");
    tab.peer.send(expected);
    assert!(tab.settle().painted && tab.slot.commits() == 3);
    assert_eq!(old.close(), Some(0));
}

fn interrupted(worker: &Path, name: &str) {
    let mut tab = Tab::open(worker, name);
    assert!(!tab.run(Action::Input).painted);
    let request = tab.slot.issue(Action::Turn).unwrap();
    tab.peer.send(request);
    let Event::Reply(running, pixels) = next(&tab.events) else {
        panic!("missing callback");
    };
    assert!(running.phase == Phase::Running && pixels.is_empty());
    assert!(tab.slot.deliver(running, pixels) && tab.slot.commits() == 1);
    // Require our signal, not the VM deadline, to end the old callback.
    tab.peer.kill();
    let (_, events) = tab.navigate(worker, "event");
    assert!(matches!(next(&events), Event::Closed));
    tab.shows("<body style='margin:0'><button>Go</button><p>idle</p>");
}

fn submissions(worker: &Path) {
    let mut tab = Tab::open(worker, "forms");
    assert_eq!(tab.run(Action::Input).submissions, 2);
    // Reload, leave and return, then recover from a killed worker. Each new
    // process reports its own count and must begin without a submission.
    for name in ["forms", "event", "forms"] {
        drop(tab.navigate(worker, name));
        let quiet = tab.run(Action::Turn);
        assert!(!quiet.ran && quiet.submissions == 0 && quiet.reads == 0);
    }
    assert_eq!(tab.run(Action::Input).submissions, 2);
    tab.peer.kill();
    assert!(matches!(next(&tab.events), Event::Closed));
    drop(tab.navigate(worker, "forms"));
    assert_eq!(tab.run(Action::Turn).submissions, 0);
}

fn refusals(worker: &Path) {
    let good = Request {
        document: 7,
        operation: 1,
        action: Action::Open,
    };
    assert_eq!(Request::decode(&good.encode()), Some(good));
    // The process must stop before replying to any of these first requests.
    for wrong in [
        Request {
            operation: 2,
            ..good
        },
        Request {
            action: Action::Input,
            ..good
        },
    ] {
        let (mut peer, events) = connect(worker, "event", 7);
        peer.send(wrong);
        assert!(matches!(next(&events), Event::Closed));
        assert_eq!(peer.close(), Some(2));
    }
    for wrong in [
        Request {
            document: 8,
            operation: 2,
            action: Action::Input,
        },
        Request {
            operation: 3,
            action: Action::Input,
            ..good
        },
        good,
        Request {
            operation: 2,
            ..good
        },
    ] {
        let (mut peer, events) = connect(worker, "event", 7);
        peer.send(good);
        assert!(matches!(next(&events), Event::Reply(..)));
        peer.send(wrong);
        assert!(matches!(next(&events), Event::Closed));
        assert_eq!(peer.close(), Some(2));
    }
    // Reject every changed header byte that has a fixed meaning. The host
    // reads a frame only after this decoder accepts all sixteen bytes.
    let reply = Reply {
        document: 7,
        operation: 1,
        phase: Phase::Done,
        ran: true,
        painted: true,
        submissions: 0,
        reads: 0,
    };
    assert_eq!(Reply::decode(&reply.encode()), Some(reply));
    for (index, value) in [(0, 0), (4, 0), (8, 0), (12, 0), (12, 3), (13, 4), (12, 1)] {
        let mut bytes: [u8; HEADER] = reply.encode();
        bytes[index] = value;
        assert!(Reply::decode(&bytes).is_none());
    }
}
