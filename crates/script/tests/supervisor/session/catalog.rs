use super::{Action, Event, Phase, Reply, Tab, next, reference};
use crate::supervisor::{Outcome, run};
use std::path::Path;

const FIRST: &str = "After the Tides";
const SECOND: &str = "The Glass Forest";
const THIRD: &str = "Map of the Moon";
const IDLE: &str = "Choose an essay";

// The host paints literal blocks, independent of the buttons, media rule,
// dataset and script in the worker. The page resets its buttons to the
// surrounding font and gives them the same four pixels of padding.
fn expected(selected: Option<&str>, status: &str) -> Vec<u8> {
    let mut html = String::from(
        "<body style='margin:0;font-size:14px;line-height:20px;color:#183746'>\
         <div style='padding-left:4px;color:white;background:#183746'>Saved essays</div>",
    );
    for title in [FIRST, SECOND, THIRD] {
        let fill = if selected == Some(title) {
            "#c9ecd9"
        } else {
            "white"
        };
        html.push_str(&format!(
            "<div style='padding-left:4px;background:{fill}'>{title}</div>"
        ));
    }
    html.push_str(&format!(
        "<div style='padding-left:4px;background:#eef2f4'>{status}</div>"
    ));
    reference::frame(&html)
}

fn shows(tab: &Tab, selected: Option<&str>, status: &str) {
    let frame = tab.slot.frame().unwrap();
    assert!(
        frame == expected(selected, status),
        "catalog frame for {status}"
    );
    for (row, title) in [FIRST, SECOND, THIRD].iter().enumerate() {
        let offset = ((30 + row * 20) * 320 + 319) * 4;
        let color = if selected == Some(*title) {
            [201, 236, 217, 255]
        } else {
            [255; 4]
        };
        assert_eq!(frame[offset..offset + 4], color, "{title}");
    }
}

fn completed(reply: Reply, painted: bool) {
    assert_eq!(reply.phase, Phase::Done);
    assert_eq!((reply.ran, reply.painted), (painted, painted));
    assert_eq!((reply.reads, reply.submissions), (0, 0));
}

fn step(tab: &mut Tab, action: Action, selected: &str, status: &str) {
    let commits = tab.slot.commits();
    let before = tab.slot.frame().unwrap().to_vec();
    completed(tab.run(action), true);
    assert_eq!(tab.slot.commits(), commits + 1);
    shows(tab, Some(selected), status);
    let status_start = 80 * 320 * 4;
    assert!(tab.slot.frame().unwrap()[status_start..] != before[status_start..]);
}

fn selections(worker: &Path) {
    let mut tab = Tab::open(worker, "catalog");
    shows(&tab, None, IDLE);
    step(&mut tab, Action::Input, FIRST, "Selected: After the Tides");
    // The second click supersedes a pending preview. One turn must
    // finish the new selection, leaving no earlier callback to run.
    step(
        &mut tab,
        Action::Input,
        SECOND,
        "Selected: The Glass Forest",
    );
    step(&mut tab, Action::Turn, SECOND, "The Glass Forest / 8 min");
    completed(tab.run(Action::Turn), false);
    shows(&tab, Some(SECOND), "The Glass Forest / 8 min");
    step(&mut tab, Action::Input, THIRD, "Selected: Map of the Moon");
    step(&mut tab, Action::Turn, THIRD, "Map of the Moon / 4 min");
    step(&mut tab, Action::Input, FIRST, "Selected: After the Tides");
    step(&mut tab, Action::Turn, FIRST, "After the Tides / 6 min");
    completed(tab.run(Action::Turn), false);
    assert_eq!(tab.slot.commits(), 8);
    assert_eq!(tab.peer.close(), Some(0));
}

fn replacement(worker: &Path) {
    let mut tab = Tab::open(worker, "catalog");
    step(&mut tab, Action::Input, FIRST, "Selected: After the Tides");
    let timer = tab.slot.issue(Action::Turn).unwrap();
    tab.peer.send(timer);
    let (mut old, events) = tab.navigate(worker, "catalog");
    shows(&tab, None, IDLE);
    completed(tab.run(Action::Turn), false);

    // Hold the fresh click at the same operation number as the retired
    // turn. Only document identity distinguishes the two valid replies.
    let click = tab.slot.issue(Action::Input).unwrap();
    let Event::Reply(late, pixels) = next(&events) else {
        panic!("missing catalog timer");
    };
    completed(late, true);
    assert_eq!(late.document, timer.document);
    assert_eq!(late.operation, click.operation);
    assert!(pixels == expected(Some(FIRST), "After the Tides / 6 min"));
    assert!(!tab.slot.deliver(late, pixels));
    assert_eq!(tab.slot.commits(), 3);
    shows(&tab, None, IDLE);
    assert_eq!(old.close(), Some(0));

    tab.peer.send(click);
    completed(tab.settle(), true);
    shows(&tab, Some(FIRST), "Selected: After the Tides");
    step(&mut tab, Action::Turn, FIRST, "After the Tides / 6 min");
    completed(tab.run(Action::Turn), false);
    assert_eq!(tab.peer.close(), Some(0));
}

fn retired_action(worker: &Path, action: Action) {
    let mut tab = Tab::open(worker, "catalog");
    let stale = tab.slot.issue(action).unwrap();
    let (mut old, _) = tab.navigate(worker, "catalog");
    assert_eq!(old.close(), Some(0));
    tab.peer.send(stale);
    assert!(matches!(next(&tab.events), Event::Closed));
    assert_eq!(tab.peer.close(), Some(2));
    shows(&tab, None, IDLE);
}

pub(super) fn check(worker: &Path) {
    selections(worker);
    replacement(worker);
    retired_action(worker, Action::Input);
    retired_action(worker, Action::Turn);
    assert_eq!(run(worker, &["catalog"]), Outcome::Code(2));
    assert_eq!(
        run(worker, &["session", "catalog", "extra"]),
        Outcome::Code(2)
    );
    println!("catalog selections, timer cancellation and replacement passed");
}
