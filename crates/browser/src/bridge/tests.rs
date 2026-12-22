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
        let page = reader_event(reader, c"open:color.html".as_ptr(), 0., 0.);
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
