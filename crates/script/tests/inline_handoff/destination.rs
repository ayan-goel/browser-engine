use super::*;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

#[test]
fn retiring_the_view_before_completion_does_not_leave_a_ticket_or_offer() {
    let mut b = Broker::public();
    let id = start(&mut b);
    let (target, pending) = Pending::start(view(), id);
    let ticket = supply(&mut b, 200, "Content-Type: text/html", BODY);
    drop(target);
    assert!(pending.finish(&mut b, ticket).is_none());
    assert!(b.finish(ticket).is_err());
}

#[test]
fn a_retired_destination_blocks_the_opening_even_when_the_document_is_current() {
    let mut b = Broker::public();
    let (target, id, offer) = candidate(&mut b, BODY);
    let ready = offer.binding().ready();
    drop(target);
    let (_replacement, _) = Pending::start(view(), id);
    let mut out = Vec::new();
    assert!(offer.send(&b, &ready, &mut out).is_none());
    assert!(out.is_empty());
}

#[test]
fn losing_the_view_between_transfers_discards_the_remaining_bytes() {
    let mut b = Broker::public();
    let (target, _, offer) = candidate(&mut b, BODY);
    let mut owner = Some(target);
    let ready = offer.binding().ready();
    let mut out = Vec::new();
    let receiver = offer.send_while(&b, &ready, &mut out, |n| {
        if n == HEADER {
            owner.take();
        }
        true
    });
    assert!(receiver.is_none());
    assert_eq!(out.len(), HEADER);

    let (target, _, awaiting, bytes) = frames::sent(&mut b);
    let mut owner = Some(target);
    let mut input = bytes.as_slice();
    let frame = awaiting.read_while(&mut input, |n| {
        if n == HEADER + 65536 {
            owner.take();
        }
        true
    });
    assert!(frame.is_none());
    assert_eq!(input.len(), bytes.len() - HEADER - 65536);
}

#[test]
fn wrong_view_and_same_size_replacement_cannot_claim_a_complete_frame() {
    for replacement in [
        View::new(8, 12, 320, 240, 2).unwrap(),
        View::new(7, 13, 320, 240, 2).unwrap(),
        View::new(7, 12, 240, 320, 2).unwrap(),
        View::new(7, 12, 320, 240, 1).unwrap(),
        view(),
    ] {
        let mut b = Broker::public();
        let (target, id, awaiting, bytes) = frames::sent(&mut b);
        let frame = awaiting.read(&bytes[..]).unwrap();
        let (other, _) = Pending::start(replacement, id);
        assert!(frame.release(&b, other, ExitStatus::from_raw(0)).is_none());
        drop(target);
    }
}

#[test]
fn returning_to_the_original_dimensions_cannot_revive_a_retired_frame() {
    let mut b = Broker::public();
    let (target, id, awaiting, bytes) = frames::sent(&mut b);
    let frame = awaiting.read(&bytes[..]).unwrap();
    drop(target);
    let (resized, _) = Pending::start(View::new(7, 12, 480, 320, 2).unwrap(), id);
    drop(resized);
    let (restored, _) = Pending::start(view(), id);
    assert!(
        frame
            .release(&b, restored, ExitStatus::from_raw(0))
            .is_none()
    );
}
