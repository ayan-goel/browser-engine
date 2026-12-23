use super::{Host, sheet_fetch};
use session::ffi::{ACCEPTED, BUSY};

const CSS: &[u8] = b"https://fixture.test/a.css";

#[test]
fn stale_render_waits_for_effects_just_like_a_broker_reply() {
    let mut tab = Host::new(1);
    tab.navigate();
    let open = tab.take(1);
    tab.current(open);
    assert_eq!(tab.late_render(open), (BUSY, 0));
    let scan = tab.take(2);
    tab.render(scan);
    assert_eq!(tab.late_render(scan), (BUSY, 0));
    let fetch = tab.take(3);
    tab.current(fetch);
    assert_eq!(tab.take(2).mode, 2);
}

#[test]
fn accepting_a_stale_render_releases_the_last_copy_without_touching_new_work() {
    let mut tab = Host::new(1);
    tab.navigate();
    let open = tab.take(1);
    tab.current(open);
    let scan = tab.take(2);
    tab.command(5);
    assert_eq!(tab.take(10).document, open.document);
    tab.navigate();
    let next = tab.take(1);
    tab.current(next);
    let active = tab.take(2);
    assert!(!tab.data().is_empty());
    assert_eq!(tab.late_render(scan), (ACCEPTED, 0));
    assert!(tab.data().is_empty());
    tab.empty();
    tab.render(active);
    assert_eq!(tab.take(3).document, next.document);
}

fn refused(status: (u32, u16), media: u16, url: &[u8], body: &[u8]) {
    let mut tab = Host::new(1);
    tab.navigate();
    let fetch = sheet_fetch(&mut tab);
    let key = (fetch.document, fetch.operation);
    assert_eq!(tab.answer(key, status, (media, 0), url, body).0, ACCEPTED);
    assert_eq!(tab.take(10).document, fetch.document);
    let fail = tab.take(11);
    assert_eq!((fail.reason, fail.retry), (10, fetch.document));
    tab.ignored(fetch.document, fetch.operation);
}

#[test]
fn a_failure_cannot_smuggle_success_fields_into_an_omission() {
    refused((7, 0), 0, b"", b"x");
    refused((7, 0), 0, CSS, b"");
    refused((7, 0), 2, b"", b"");
    refused((7, 404), 0, b"", b"");
    refused((2, 0), 0, b"", b"");
}

#[test]
fn only_terminal_http_codes_can_continue_discovery() {
    for code in [0, 199, 200, 301, 302, 303, 307, 308, 600] {
        refused((6, code), 0, b"", b"");
    }
    for code in [201, 300, 304, 404, 599] {
        let mut tab = Host::new(1);
        tab.navigate();
        let fetch = sheet_fetch(&mut tab);
        let key = (fetch.document, fetch.operation);
        assert_eq!(tab.answer(key, (6, code), (0, 0), b"", b"").0, ACCEPTED);
        let omitted = tab.take(9);
        assert_eq!((omitted.reason, omitted.http_status), (5, code));
        assert_eq!(tab.take(2).mode, 2);
    }
}

#[test]
fn a_success_requires_a_canonical_fragment_free_url_and_no_http_error() {
    refused((0, 0), 2, b"https://fixture.test/a.css#x", b"p{}");
    refused((0, 0), 2, b"https://fixture.test/./a.css", b"p{}");
    refused((0, 404), 2, CSS, b"p{}");
}

#[test]
fn sheet_receipts_match_the_role_and_its_own_size_limit() {
    refused((0, 0), 3, CSS, b"\x89PNG\r\n\x1a\n");
    refused((0, 0), 2, CSS, &vec![b' '; resources::page::SHEET + 1]);
    for size in [resources::page::SHEET - 1, resources::page::SHEET] {
        let mut tab = Host::new(1);
        tab.navigate();
        let fetch = sheet_fetch(&mut tab);
        let key = (fetch.document, fetch.operation);
        let bytes = vec![b' '; size];
        assert_eq!(tab.answer(key, (0, 0), (2, 0), CSS, &bytes).0, ACCEPTED);
        assert_eq!(tab.take(2).mode, 2);
    }
}
