use super::probe::*;
use super::*;
use crate::bridge::{reader_event, reader_free, reader_new, reader_release};
use std::ffi::CStr;

#[test]
fn only_the_current_job_can_publish_a_fixed_reply() {
    // SAFETY: Each handle stays on this thread and outlives its last borrow.
    unsafe {
        let session = reader_new();
        let sibling = reader_new();
        for owner in [session, sibling] {
            reader_release(reader_event(owner, c"open:guide.html".as_ptr(), 0., 0.));
        }
        let first = reader_dispatch(session);
        let mut next = ptr::null_mut();
        assert!(reader_probe_reply(session, first, 1, &mut next).is_null());
        assert!(next.is_null());
        reader_prepare(first);
        for (owner, code) in [(sibling, 1), (session, 0), (session, 255)] {
            assert!(reader_probe_reply(owner, first, code, &mut next).is_null());
            assert!(next.is_null());
            assert_eq!((*owner).generation, 1);
        }
        let redirect = reader_probe_reply(session, first, 1, &mut next);
        assert!(!redirect.is_null() && !next.is_null());
        assert_eq!(
            CStr::from_ptr((*redirect).pending).to_bytes(),
            crate::site::COLOR.as_bytes()
        );
        reader_release(redirect);
        let mut ignored = ptr::null_mut();
        for code in 1..=5 {
            assert!(reader_probe_reply(session, first, code, &mut ignored).is_null());
            assert!(ignored.is_null());
        }
        assert_eq!((*session).generation, 2);
        let mut frame = ptr::null_mut();
        assert!(!reader_deliver(session, first, &mut frame));
        reader_prepare(next);
        assert!(reader_deliver(session, next, &mut frame));
        reader_release(frame);
        let counts = reader_probe_counts(session);
        assert_eq!((counts.requests, counts.commits), (2, 1));
        reader_job_free(first);
        reader_job_free(next);
        reader_free(session);
        reader_free(sibling);
    }
}

#[test]
fn stopped_jobs_cannot_fail_a_new_load_of_the_same_address() {
    // SAFETY: The reader and both jobs have unique owners. The test retains
    // the retired job until the new ticket has resolved.
    unsafe {
        let session = reader_new();
        let open = c"open:guide.html".as_ptr();
        reader_release(reader_event(session, open, 0., 0.));
        let old = reader_dispatch(session);
        reader_prepare(old);
        reader_release(reader_event(session, c"stop".as_ptr(), 0., 0.));
        reader_release(reader_event(session, open, 0., 0.));
        let current = reader_dispatch(session);
        reader_prepare(current);
        let mut next = ptr::null_mut();
        assert!(reader_probe_reply(session, old, 3, &mut next).is_null());
        assert_eq!((*session).generation, 3);
        let failure = reader_probe_reply(session, current, 3, &mut next);
        assert!(!failure.is_null() && next.is_null());
        assert_eq!(
            (*session).reader.snapshot().error,
            Some("Certificate verification failed.")
        );
        reader_release(failure);
        let counts = reader_probe_counts(session);
        assert_eq!((counts.requests, counts.commits), (2, 0));
        reader_job_free(old);
        reader_job_free(current);
        reader_free(session);
    }
}
