//! Drive the C interface with the controlled broker and the interpreted
//! renderer over real pipes. Test executable only. Run tests/session.sh.
#[path = "session-check/service.rs"]
mod service;
#[path = "session-check/shell.rs"]
mod shell;
#[path = "session-check/windows.rs"]
mod windows;

use broker::pool::Pool;

use protocol::render::{self, Mode};
use protocol::{Operation, PageFrame, PageRequest, Resource, Window};
use shell::{Shell, Taken};
use std::path::Path;

const WIDTH: u16 = 1024;
const HEIGHT: u16 = 1800;
const COMMIT: u32 = 5;
const OMIT: u32 = 9;
const CANCEL: u32 = 10;
const FAIL: u32 = 11;

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [broker, synthetic, renderer] = args.as_slice() else {
        panic!("Expected two synthetic brokers and the renderer")
    };
    let renderer = Path::new(renderer);
    let pool = Pool::new(Path::new(broker)).unwrap();
    let mut shell = Shell::new(&pool, renderer, (WIDTH, HEIGHT));
    let frame = redirected_page(&mut shell);
    link(&mut shell, &frame);
    failures(&mut shell);
    partial(&mut shell);
    late_reply(&mut shell);
    let last = shell.command(6, 0);
    // The visible page and the ones that Back could still show all end.
    assert!((1..=7).contains(&last.len()));
    assert!(last.iter().all(|e| e.record.kind == CANCEL));
    // The wire 3 example runs the same in-memory peers as the wire 2 one.
    let pool = Pool::public(Path::new(synthetic)).unwrap();
    let mut shell = Shell::new(&pool, renderer, (WIDTH, 256));
    windows::check(&mut shell, &frame);
    let last = shell.command(6, 0);
    assert!(!last.is_empty() && last.iter().all(|e| e.record.kind == CANCEL));
    println!("Session reached every outcome over the controlled services");
}

/// Paint the same files natively from a manifest written by hand, so neither
/// the session nor the interpreter supplies its own expected result.
fn reference() -> PageFrame {
    macro_rules! file {
        ($name:literal) => {
            include_bytes!(concat!("../../../tests/fixtures/", $name)).to_vec()
        };
    }
    let sheet = String::from_utf8(file!("color.css")).unwrap();
    let request = PageRequest {
        window: Window {
            width: WIDTH,
            height: HEIGHT,
            offset: 0,
        },
        style_blocks: 0,
        html: file!("color.html"),
        resources: [
            ("./color.css".to_owned(), Resource::Sheet(sheet)),
            (
                "pattern.png".to_owned(),
                Resource::Image(file!("pattern.png")),
            ),
            (
                "pattern.jpg".to_owned(),
                Resource::Image(file!("pattern.jpg")),
            ),
            (
                "pattern.gif".to_owned(),
                Resource::Image(file!("pattern.gif")),
            ),
        ]
        .into(),
    };
    let id = Operation::new(1, 1, 1).unwrap();
    let (mut packet, mut reply) = (vec![], vec![]);
    request.write(&mut packet, id).unwrap();
    render::serve(Mode::Page, id, packet.as_slice(), &mut reply).unwrap();
    PageFrame::read(reply.as_slice(), id, request.window).unwrap()
}

fn only(effects: &[Taken], kind: u32) -> &Taken {
    let mut found = effects.iter().filter(|e| e.record.kind == kind);
    let first = found.next().expect("missing effect");
    assert!(found.next().is_none(), "repeated effect {kind}");
    first
}

fn redirected_page(shell: &mut Shell) -> PageFrame {
    let effects = shell.go("https://fixture.test/old/start#sample");
    let commit = only(&effects, COMMIT);
    assert_eq!(commit.text, "https://fixture.test/color.html#sample");
    let expected = reference();
    assert_eq!(commit.title, "The color of a pixel");
    assert_eq!(commit.record.content_height, expected.content_height);
    let difference = commit
        .data
        .iter()
        .zip(&expected.rgba)
        .position(|(a, b)| a != b);
    assert_eq!((commit.data.len(), difference), (expected.rgba.len(), None));
    let missing = only(&effects, OMIT);
    assert_eq!(missing.text, "absent.png");
    assert_eq!(
        (missing.record.reason, missing.record.http_status),
        (5, 404)
    );
    assert_eq!(shell.fetched, 5);
    println!(
        "Redirect committed with {} matching RGBA bytes and one 404 image left out",
        commit.data.len()
    );
    expected
}

fn link(shell: &mut Shell, frame: &PageFrame) {
    let hit = frame.hits.iter().rev().find(|hit| hit.target.is_some());
    let hit = hit.expect("the fixture has one link");
    let effects = shell.click(hit.left, hit.top);
    assert_eq!(effects[0].text, "https://fixture.test/index.html");
    // The controlled broker has no such page, which it reports as denied.
    let failure = only(&effects, FAIL);
    assert_eq!((failure.record.reason, failure.record.retry), (1, 0));
    println!("Link opened its own document and its refusal kept the page");
}

fn failures(shell: &mut Shell) {
    for (path, reason, http, retry) in [
        ("wrong-cert", 4, 0, false),
        ("status", 5, 503, true),
        ("transport", 3, 0, true),
        ("protocol", 3, 0, true),
        ("cross-origin", 6, 0, false),
        ("color.html?private", 1, 0, false),
        // A part that times out is left out. Here the parent's own limit
        // ended the child as well, so the next part has nobody to ask.
        ("stalled", 10, 0, true),
    ] {
        let effects = shell.go(&format!("https://fixture.test/{path}"));
        assert!(effects.iter().all(|e| e.record.kind != COMMIT), "{path}");
        only(&effects, CANCEL);
        let failure = &only(&effects, FAIL).record;
        let found = (failure.reason, failure.http_status, failure.retry != 0);
        assert_eq!(found, (reason, http, retry), "{path}");
        assert!(!failure.can_go_back && !failure.can_go_forward);
        if path == "status" {
            let offer = failure.retry;
            let again = shell.command(4, offer);
            assert_eq!(only(&again, FAIL).record.http_status, 503);
            assert!(shell.command(4, offer).is_empty());
        }
    }
    println!("Certificate, status, transport, policy and timeout failures kept the page");
}

fn partial(shell: &mut Shell) {
    let effects = shell.go("https://fixture.test/partial");
    let omitted: Vec<_> = effects
        .iter()
        .filter(|e| e.record.kind == OMIT)
        .map(|e| (e.text.as_str(), e.record.reason))
        .collect();
    let expected = [
        ("pattern.gif", 6),
        ("policy", 6),
        ("status", 5),
        ("wrong-cert", 4),
        ("transport", 3),
        ("absent.png", 5),
    ];
    assert_eq!(omitted, expected);
    assert!(only(&effects, COMMIT).record.can_go_back);
    let effects = shell.command(1, 0);
    let commit = only(&effects, COMMIT);
    assert_eq!(commit.text, "https://fixture.test/color.html#sample");
    assert!(commit.record.can_go_forward && !commit.record.can_go_back);
    println!("Six local failures kept their page and Back drew its page again");
}

fn late_reply(shell: &mut Shell) {
    // Stop at each step after its service has answered, then deliver.
    for step in 0..=8 {
        shell.hold = Some(step);
        let effects = shell.go("https://fixture.test/color.html");
        assert!(effects.iter().all(|e| e.record.kind != COMMIT));
        only(&shell.command(5, 0), CANCEL);
        assert!(shell.release().is_empty(), "late reply at step {step}");
    }
    let effects = shell.command(2, 0);
    assert_eq!(only(&effects, COMMIT).text, "https://fixture.test/partial");
    println!("Stop retired nine held replies and Forward still worked");
}
