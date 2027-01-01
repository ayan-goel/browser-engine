//! Wire 3 synthetic receipts and the same v4 renderer as the fixture run.
use super::{CANCEL, COMMIT, FAIL, PageFrame, Shell, Taken, WIDTH, only};

const COLOR: &str = "https://fixture.test/color.html";
const SHOW: u32 = 6;

pub fn check(shell: &mut Shell, reference: &PageFrame) {
    let effects = shell.go(COLOR);
    let commit = only(&effects, COMMIT);
    assert_eq!(commit.title, reference.title);
    assert_eq!(commit.record.content_height, reference.content_height);
    let effects = shell.scroll(256);
    let next = only(&effects, SHOW);
    assert_eq!((next.record.scroll, next.record.offset), (256, 256));
    assert_eq!(next.record.content_height, reference.content_height);
    assert_eq!(only(&effects, 7).record.operation, commit.record.operation);
    let stride = usize::from(WIDTH) * 4;
    assert!(next.data == reference.rgba[256 * stride..512 * stride]);
    assert_eq!(shell.fetched, 5);

    shell.hold = Some(0);
    let held = shell.scroll(512);
    assert_eq!(only(&held, 4).record.offset, 512);
    assert!(shell.resize(640, 256).is_empty());
    let effects = shell.release();
    let new = only(&effects, SHOW);
    assert_eq!((new.record.width, new.record.offset), (640, 512));
    assert!(new.record.operation > only(&held, 4).record.operation);
    println!("Later rows matched the full image and a resize retired the old window");

    bad_results(shell);
    restrictions(shell);
}

fn rejected(effects: &[Taken], reason: u32) {
    assert_eq!(effects.len(), 2);
    only(effects, CANCEL);
    let failure = only(effects, FAIL);
    assert_eq!(failure.record.reason, reason);
    assert!(!failure.record.can_go_back && !failure.record.can_go_forward);
}

fn bad_results(shell: &mut Shell) {
    // Change one field on a genuine reply while keeping the callback current.
    // Cover version, role, operation, window offset, extent and title text.
    for (step, index, value) in [
        (1, 2, 3),
        (3, 3, 4),
        (1, 20, 0),
        (8, 36, 1),
        (8, 43, 1),
        (8, 46, b'\n'),
    ] {
        shell.hold = Some(step);
        shell.go(COLOR);
        let bytes = shell.held_renderer();
        assert_ne!(bytes[index], value);
        bytes[index] = value;
        rejected(&shell.release(), 8);
    }
    // A bad HTML mask, a sheet mask and a mask on the local 404 must
    // all end the load. The 404 cannot degrade to a normal omission.
    for (step, bits) in [(0, 4), (2, 1), (7, 2)] {
        shell.hold = Some(step);
        shell.go(COLOR);
        *shell.held_receipt().1 = bits;
        rejected(&shell.release(), 10);
    }
    shell.hold = Some(0);
    shell.go(COLOR);
    let (receipt, _) = shell.held_receipt();
    receipt.as_mut().unwrap().body = vec![b'x'; protocol::PageRequest::MAX_HTML + 1];
    rejected(&shell.release(), 7);
    println!("Malformed v4 replies and misplaced broker policy kept history intact");
}

fn masks(effects: &[Taken], bits: u8, modes: &[u8]) {
    let mut actual = vec![];
    for item in effects.iter().filter(|e| e.record.mode != 0) {
        assert_eq!(item.data[2], 4);
        assert_eq!(item.data[40], bits);
        actual.push(item.record.mode);
    }
    assert_eq!(actual, modes);
}

fn restrictions(shell: &mut Shell) {
    let csp = shell.go("https://fixture.test/csp");
    masks(&csp, 3, &[1, 2, 3]);
    only(&csp, COMMIT);
    masks(&shell.resize(80, 64), 3, &[3]);

    // The broker's CSP fixture has no styles. Supply an authored receipt at
    // the ABI to distinguish both bits in discovery and in actual pixels.
    let html = b"<style>body{background:#f00}#x{display:none}</style>\
        <body style='background:#00f'><br><img id=x src=pattern.png>\
        <img style='display:none' src=pattern.gif>";
    for bits in 0u8..=3 {
        shell.hold = Some(0);
        shell.go(COLOR);
        let (reply, mask) = shell.held_receipt();
        reply.as_mut().unwrap().body = html.to_vec();
        *mask = bits;
        let effects = shell.release();
        masks(&effects, bits, &[1, 2, 3]);
        let expected: &[&str] = match bits {
            0 => &[],
            1 => &["pattern.png"],
            2 => &["pattern.gif"],
            _ => &["pattern.png", "pattern.gif"],
        };
        let names = effects
            .iter()
            .filter(|e| e.record.kind == 3)
            .map(|e| e.text.split('\n').next().unwrap());
        assert_eq!(names.collect::<Vec<_>>(), expected);
        let rgb = match bits {
            0 | 1 => [0, 0, 255],
            2 => [255, 0, 0],
            _ => [255, 255, 255],
        };
        let pixel = (10 * 80 + 10) * 4;
        assert_eq!(&only(&effects, COMMIT).data[pixel..pixel + 3], &rgb);
    }
    println!("Broker CSP survived reflow and all four masks controlled fetches and pixels");
}
