mod allocations;
mod host;
mod pipeline;
mod receipts;

use host::Host;
use session::ffi::{ACCEPTED, BUSY, Record};

fn sheet_fetch(tab: &mut Host) -> Record {
    let open = tab.take(1);
    tab.current(open);
    let scan = tab.take(2);
    tab.render(scan);
    tab.take(3)
}

#[test]
fn foreign_and_replaced_opens_leave_the_new_ticket_live() {
    let mut tab = Host::new(1);
    let mut other = Host::new(2);
    tab.navigate();
    other.navigate();
    let first = tab.take(1);
    let foreign = other.take(1);
    tab.ignored(foreign.document, 1);
    tab.ignored(first.document, 2);
    tab.navigate();
    assert_eq!(tab.take(10).document, first.document);
    assert_eq!(tab.deliver(first.document, 1, 0), (BUSY, 0));
    let next = tab.take(1);
    tab.ignored(first.document, 1);
    tab.current(next);
    assert_eq!(tab.take(2).document, next.document);
    other.current(foreign);
    assert_eq!(other.take(2).document, foreign.document);
}

#[test]
fn the_same_fetch_number_cannot_cross_documents() {
    let mut tab = Host::new(1);
    let mut other = Host::new(2);
    tab.navigate();
    other.navigate();
    let first = sheet_fetch(&mut tab);
    let foreign = sheet_fetch(&mut other);
    tab.navigate();
    assert_eq!(tab.take(10).document, first.document);
    let current = sheet_fetch(&mut tab);
    assert_eq!(current.operation, first.operation);
    assert_eq!(current.operation, foreign.operation);
    tab.ignored(first.document, first.operation);
    tab.ignored(foreign.document, foreign.operation);
    tab.current(current);
    assert_eq!(tab.take(2).document, current.document);
}

#[test]
fn stop_and_close_retire_both_open_and_fetch() {
    for command in [5, 6] {
        for fetching in [false, true] {
            let mut tab = Host::new(1);
            tab.navigate();
            let work = if fetching {
                sheet_fetch(&mut tab)
            } else {
                tab.take(1)
            };
            tab.command(command);
            assert_eq!(tab.take(10).document, work.document);
            tab.ignored(work.document, work.operation);
        }
    }
}

#[test]
fn only_the_outstanding_broker_call_can_supply_bytes() {
    let mut tab = Host::new(1);
    tab.navigate();
    let open = tab.take(1);
    let doc = open.document;
    tab.current(open);
    let sheets = tab.take(2);
    assert_eq!(sheets.operation, 1);
    assert!(!tab.data().is_empty());
    tab.ignored(doc, 1);
    // Even a no-op accepted event ends the previous effect's copy lifetime.
    assert!(tab.data().is_empty());
    tab.ignored(doc, 2);
    tab.render(sheets);
    assert_eq!(tab.deliver(doc, 2, 0), (BUSY, 0));
    let fetch = tab.take(3);
    assert_eq!(fetch.operation, 2);
    tab.ignored(doc, 1);
    tab.ignored(doc, 3);
    tab.current(fetch);
    let images = tab.take(2);
    assert_eq!(images.operation, 2);
    tab.ignored(doc, 2);
    tab.render(images);
    let raster = tab.take(4);
    tab.ignored(doc, raster.operation);
    tab.render(raster);
    assert_eq!(tab.take(5).document, doc);
    assert_eq!(tab.data(), [1, 2, 3, 255]);
    tab.ignored(doc, 1);
    tab.ignored(doc, 2);
    tab.command(3);
    assert_ne!(tab.take(1).document, doc);
    tab.empty();
}

#[test]
fn a_malformed_current_fetch_still_retires_the_load() {
    let mut tab = Host::new(1);
    tab.navigate();
    let fetch = sheet_fetch(&mut tab);
    assert_eq!(tab.deliver(fetch.document, fetch.operation, 1).0, ACCEPTED);
    assert_eq!(tab.take(10).document, fetch.document);
    let failure = tab.take(11);
    assert_eq!((failure.reason, failure.retry), (10, fetch.document));
    tab.ignored(fetch.document, fetch.operation);
}
