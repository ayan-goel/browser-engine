use super::*;
use crate::profile::storage_tests::Temporary;
use crate::site::{GUIDE, HOME};
use std::ptr;

fn request(root: &Temporary) -> Request {
    Request {
        version: 1,
        mode: 1,
        action: 0,
        expected: 0,
        directory: Bytes::from(root.0.to_str().unwrap()),
        fields: ptr::null(),
        count: 0,
    }
}

fn status(req: &Request) -> u32 {
    // SAFETY: Every accepted range is backed by a live test input. Release
    // the returned allocation exactly once after checking for a data leak.
    unsafe {
        let reply = profile_run(req);
        assert!(!reply.is_null());
        let status = (*reply).status;
        if status != 0 {
            assert_eq!((*reply).count, 0);
            assert_eq!((*reply).revision, 0);
        }
        profile_release(reply);
        status
    }
}

#[test]
fn malformed_requests_fail_before_dispatch() {
    let root = Temporary::new();
    let mut req = request(&root);
    req.version = 0;
    assert_eq!(status(&req), 7);
    req.version = 1;
    req.mode = 2;
    assert_eq!(status(&req), 1);
    req.mode = 0;
    assert_eq!(status(&req), 2);
    req.mode = 1;
    req.action = 99;
    assert_eq!(status(&req), 2);
    req.action = 3;
    req.count = 17;
    assert_eq!(status(&req), 3);
    req.count = 1;
    assert_eq!(status(&req), 2);
    let field = Bytes::from("bad\0key");
    req.fields = &field;
    assert_eq!(status(&req), 2);
    let invalid = Bytes {
        data: [255u8].as_ptr(),
        length: 1,
    };
    req.fields = &invalid;
    assert_eq!(status(&req), 2);
    assert_eq!(std::fs::read_dir(&root.0).unwrap().count(), 0);
    // SAFETY: Null requests and releases are explicit ABI cases.
    unsafe {
        let result = profile_run(ptr::null());
        assert_eq!((*result).status, 2);
        profile_release(result);
        profile_release(ptr::null());
    }
}

#[test]
fn replies_survive_replacement_and_own_their_label_bytes() {
    let root = Temporary::new();
    let mut req = request(&root);
    let fields = [Bytes::from(GUIDE), Bytes::from("Trip")];
    req.action = 4;
    req.count = 1;
    req.fields = fields.as_ptr();
    assert_eq!(status(&req), 0);
    req.action = 5;
    req.expected = 1;
    req.count = 2;
    // SAFETY: Inputs outlive dispatch. The earlier reply remains live
    // through the later edit and is released only after reading its rows.
    unsafe {
        let reply = profile_run(&req);
        assert_eq!((*reply).status, 0);
        req.action = 6;
        req.count = 1;
        assert_eq!(status(&req), 6);
        req.expected = 2;
        assert_eq!(status(&req), 0);
        assert_eq!((*reply).count, 1);
        let row = &*(*reply).rows;
        assert_eq!(row.kind, 2);
        assert_eq!(row.key.read(128).unwrap(), GUIDE);
        assert_eq!(row.label.read(128).unwrap(), "Trip");
        profile_release(reply);
    }
    let new_key = Bytes::from(HOME);
    req.fields = &new_key;
    req.expected = 3;
    assert_eq!(status(&req), 5);
}

#[test]
fn removing_one_visit_rejects_wrong_arity_private_and_stale_requests() {
    let root = Temporary::new();
    let mut req = request(&root);
    let fields = [Bytes::from(GUIDE), Bytes::from(HOME)];
    req.action = 13;
    req.fields = fields.as_ptr();
    assert_eq!(status(&req), 2);
    req.count = 2;
    assert_eq!(status(&req), 2);
    req.count = 1;
    req.mode = 2;
    assert_eq!(status(&req), 1);
    assert_eq!(std::fs::read_dir(&root.0).unwrap().count(), 0);
    req.mode = 1;
    assert_eq!(status(&req), 5);
    req.expected = 1;
    assert_eq!(status(&req), 6);
}

#[test]
fn a_position_crosses_the_boundary_as_one_bounded_number() {
    let root = Temporary::new();
    let mut req = request(&root);
    let mut send = |action, expected, values: &[&str]| {
        let fields: Vec<_> = values.iter().map(|&text| Bytes::from(text)).collect();
        (req.action, req.expected) = (action, expected);
        (req.fields, req.count) = (fields.as_ptr(), fields.len());
        // SAFETY: The fields outlive the call. Copy both numbers before the
        // single release of the reply.
        unsafe {
            let reply = profile_run(&req);
            let first = ((*reply).count > 0).then(|| (*(*reply).rows).position);
            let result = ((*reply).status, first);
            profile_release(reply);
            result
        }
    };
    assert_eq!(send(14, 0, &[GUIDE, "573"]), (4, None));
    assert_eq!(send(1, 0, &[]), (0, None));
    assert_eq!(send(14, 1, &[GUIDE, "573"]), (5, None));
    assert_eq!(send(3, 1, &[GUIDE]), (0, Some(-1)));
    assert_eq!(send(14, 2, &[GUIDE]), (2, None));
    assert_eq!(send(14, 2, &[GUIDE, "1001"]), (3, None));
    assert_eq!(send(14, 2, &[GUIDE, "-1"]), (2, None));
    assert_eq!(send(14, 2, &[GUIDE, "573"]), (0, Some(573)));
    assert_eq!(send(12, 0, &["guide"]), (0, Some(573)));
    assert_eq!(send(14, 2, &[GUIDE, "9"]), (6, None));
}

#[test]
fn reopen_query_requires_a_live_current_frame_and_a_fixture_key() {
    use crate::bridge::{reader_event, reader_free, reader_new, reader_release};

    let reader = reader_new();
    // SAFETY: Test strings are static. The main-thread owner retains both
    // allocations through all borrows and releases each exactly once.
    unsafe {
        let frame = reader_event(reader, c"resize".as_ptr(), 320., 400.);
        assert!(!frame.is_null());
        let generation = (*frame).generation;
        assert!(profile_can_keep_closed(reader, generation, GUIDE.into()));
        assert!(!profile_can_keep_closed(reader, generation, HOME.into()));
        assert!(!profile_can_keep_closed(reader, generation, "bad".into()));
        assert!(!profile_can_keep_closed(
            reader,
            generation - 1,
            GUIDE.into()
        ));
        assert!(!profile_can_keep_closed(
            ptr::null(),
            generation,
            GUIDE.into()
        ));
        reader_release(frame);
        reader_free(reader);
    }
}
