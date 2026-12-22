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
