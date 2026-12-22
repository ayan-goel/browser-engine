use super::navigation::*;
use super::*;

#[test]
fn snapshot_is_owned_and_null_inputs_do_not_dispatch() {
    let reader = reader_new();
    assert!(!reader.is_null());
    // SAFETY: The test owns each handle, releases it once and only borrows
    // snapshot memory while the independent allocation is alive.
    unsafe {
        assert!(reader_event(reader, ptr::null(), 0., 0.).is_null());
        let frame = reader_event(reader, c"resize".as_ptr(), 640., 400.);
        assert!(!frame.is_null());
        reader_free(reader);
        let header = &*frame;
        assert!(!header.can_back);
        assert!(header.run_count > 0);
        assert_eq!(CStr::from_ptr(header.title).to_bytes(), b"Reading the web");
        reader_release(frame);
        reader_release(ptr::null());
    }
}

#[test]
fn only_current_generation_can_draw_or_measure() {
    let reader = reader_new();
    // SAFETY: Calls are synchronous and no pixel reference escapes an event.
    unsafe {
        let home = reader_event(reader, c"resize".as_ptr(), 320., 400.);
        let old = (*home).generation;
        let pending = reader_event(reader, c"open:color.html".as_ptr(), 0., 0.);
        let job = reader_dispatch(reader);
        reader_prepare(job);
        let mut page = ptr::null_mut();
        assert!(reader_deliver(reader, job, &mut page));
        reader_job_free(job);
        reader_release(pending);
        let now = (*page).generation;
        assert!(now > old);
        assert!(reader_pixels(reader, old, 320, 400, 1.).is_null());
        assert!(reader_pixels(reader, now, 320, 400, f64::NAN).is_null());
        assert!(reader_pixels(reader, now, usize::MAX, 400, 1.).is_null());
        assert_eq!(reader_prefix(reader, old, 0, 3), 0.);
        assert!(reader_prefix(reader, now, 0, 3) > 0.);
        assert_eq!(reader_prefix(reader, now, usize::MAX, 1), 0.);
        let pixels = reader_pixels(reader, now, 320, 400, 1.);
        assert!(!pixels.is_null());
        // The header starts at 7% of the viewport, 32 CSS pixels down.
        let frame = std::slice::from_raw_parts(pixels, 320 * 400 * 4);
        let sample = (40 * 320 + 30) * 4;
        assert_eq!(&frame[sample..sample + 4], &[23, 78, 86, 255]);
        let baseline = frame.to_vec();
        let scaled = reader_pixels(reader, now, 640, 800, 2.);
        assert!(!scaled.is_null());
        let replay = reader_pixels(reader, now, 320, 400, 1.);
        assert_eq!(baseline, std::slice::from_raw_parts(replay, baseline.len()));
        reader_release(home);
        reader_release(page);
        reader_free(reader);
    }
}

#[test]
fn opening_a_document_does_not_commit_on_the_input_stack() {
    let reader = reader_new();
    // SAFETY: The input frame and reader each have one owner for this call.
    unsafe {
        let frame = reader_event(reader, c"open:guide.html".as_ptr(), 0., 0.);
        let committed = (*frame).can_back;
        reader_release(frame);
        reader_free(reader);
        assert!(!committed, "input returned a committed replacement");
    }
}

#[test]
fn stale_and_foreign_delivery_preserve_frame_and_pending_identity() {
    let first = reader_new();
    let second = reader_new();
    // SAFETY: Each job is uniquely borrowed for preparation and delivery.
    // The readable strings live until release of the corresponding frame.
    unsafe {
        reader_release(reader_event(first, c"resize".as_ptr(), 320., 240.));
        let a = reader_event(first, c"open:guide.html".as_ptr(), 0., 0.);
        let late = reader_dispatch(first);
        assert!(!late.is_null() && reader_dispatch(first).is_null());
        reader_prepare(late);
        let b = reader_event(first, c"open:color.html".as_ptr(), 0., 0.);
        let current = reader_dispatch(first);
        reader_prepare(current);
        let sibling = reader_event(second, c"open:color.html".as_ptr(), 0., 0.);
        let mut output = ptr::null_mut();
        assert!(!reader_deliver(second, current, &mut output));
        assert!(output.is_null());
        assert!(reader_deliver(first, current, &mut output));
        let committed = output;
        assert!((*committed).pending.is_null() && (*committed).can_back);
        let generation = (*committed).generation;
        let pixels = reader_pixels(first, generation, 320, 240, 1.);
        assert!(!pixels.is_null());

        for old in [late, current] {
            assert!(!reader_deliver(first, old, &mut output));
            assert!(output.is_null());
            assert!(reader_prefix(first, generation, 0, 2) > 0.);
            assert_eq!((*first).pixels.as_ptr(), pixels);
            reader_job_free(old);
        }
        assert_eq!(
            CStr::from_ptr((*a).pending).to_bytes(),
            crate::site::GUIDE.as_bytes()
        );
        let queued = reader_dispatch(second);
        assert!(!queued.is_null());
        reader_free(second);
        reader_prepare(queued);
        assert!(!reader_deliver(first, queued, &mut output));
        reader_job_free(queued);
        reader_free(first);
        for frame in [a, b, sibling, committed] {
            reader_release(frame);
        }
    }
}

#[test]
fn a_missing_result_only_fails_its_own_navigation() {
    fn transferable<T: Send>() {}
    transferable::<Job>();
    let reader = reader_new();
    // SAFETY: Unstarted jobs stay exclusively on the owner thread.
    unsafe {
        let mut frame = ptr::null_mut();
        reader_release(reader_event(reader, c"open:guide.html".as_ptr(), 0., 0.));
        let stopped = reader_dispatch(reader);
        reader_release(reader_event(reader, c"stop".as_ptr(), 0., 0.));
        reader_release(reader_event(reader, c"open:guide.html".as_ptr(), 0., 0.));
        let retry = reader_dispatch(reader);
        assert!(!reader_deliver(reader, stopped, &mut frame));
        assert!(reader_deliver(reader, retry, &mut frame));
        assert!(!(*frame).can_back && (*frame).pending.is_null());
        assert!((*reader).reader.snapshot().error.is_some());
        assert_eq!(
            CStr::from_ptr((*frame).failed_address).to_bytes(),
            b"fixture://reader/guide.html"
        );
        assert!((*frame).retry > 0);
        reader_release(frame);
        reader_job_free(stopped);
        reader_job_free(retry);
        reader_release(reader_event(reader, c"open:#navigation".as_ptr(), 0., 0.));
        assert!(reader_dispatch(reader).is_null());
        assert!((*reader).reader.snapshot().url.ends_with("#navigation"));
        reader_free(reader);
    }
}
